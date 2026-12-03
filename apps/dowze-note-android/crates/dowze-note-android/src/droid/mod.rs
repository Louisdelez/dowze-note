//! Android driven from Rust over JNI (no Java source): globals, native methods of the generated
//! classes (`dowze_note_android_core::jclasses`), Storage Access Framework, share sheet, runtime
//! permissions, foreground service, locale, links.
//!
//! Threads: the Slint event loop runs on android-activity's native thread; Android calls our
//! native methods on its UI thread. Results cross back with `slint::invoke_from_event_loop`.

pub mod back;
pub mod natives;
pub mod saf;
pub mod service;

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::objects::{GlobalRef, JObject, JObjectArray, JString, JValue};
use jni::{JNIEnv, JavaVM};

pub use dowze_note_android_core::jclasses;

static VM: OnceLock<JavaVM> = OnceLock::new();
/// Current activity. Replaced when Android recreates the activity in the same process (Back,
/// then relaunch): `android_main` runs again on a new thread with a new `NativeActivity`.
static ACTIVITY: std::sync::RwLock<Option<&'static GlobalRef>> = std::sync::RwLock::new(None);
/// Generated classes, resolved with the application class loader (in `JNI_OnLoad`).
static CLASSES: OnceLock<HashMap<&'static str, GlobalRef>> = OnceLock::new();

pub type JResult<T> = Result<T, String>;

/// Converts a JNI error, clearing (and logging) any pending Java exception.
pub fn jerr(env: &mut JNIEnv, e: jni::errors::Error) -> String {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    e.to_string()
}

macro_rules! jtry {
    ($env:expr, $e:expr) => {
        match $e {
            Ok(v) => v,
            Err(err) => return Err($crate::droid::jerr($env, err)),
        }
    };
}
pub(crate) use jtry;

pub fn set_vm(vm: JavaVM) {
    let _ = VM.set(vm);
}

pub fn vm() -> Option<&'static JavaVM> {
    VM.get()
}

pub fn set_classes(c: HashMap<&'static str, GlobalRef>) {
    let _ = CLASSES.set(c);
}

pub fn class(name: &str) -> Option<&'static GlobalRef> {
    CLASSES.get()?.get(name)
}

/// Records the activity (`AndroidApp::activity_as_ptr`) as a global reference.
pub fn set_activity(env: &mut JNIEnv, activity: &JObject) {
    if let Ok(g) = env.new_global_ref(activity) {
        // The previous reference is leaked on purpose (a few bytes per recreation): callers may
        // still hold `&'static` borrows of it on other threads.
        *ACTIVITY.write().unwrap() = Some(Box::leak(Box::new(g)));
    }
}

pub fn activity() -> Option<&'static GlobalRef> {
    *ACTIVITY.read().unwrap()
}

/// Runs `f` with a JNI environment for the current thread (attached permanently: the Slint
/// thread calls Java often).
pub fn with_env<R>(f: impl FnOnce(&mut JNIEnv) -> JResult<R>) -> JResult<R> {
    let vm = vm().ok_or("JVM absente")?;
    let mut env = vm.attach_current_thread_permanently().map_err(|e| e.to_string())?;
    // Local frame: the Slint thread never returns to Java, so local references must be freed
    // explicitly. Results are Rust values (no local reference escapes).
    let framed = env.push_local_frame(64).is_ok();
    let r = f(&mut env);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    if framed {
        let _ = unsafe { env.pop_local_frame(&JObject::null()) };
    }
    r
}

/// Runs `f` with the environment and the activity.
pub fn with_activity<R>(f: impl FnOnce(&mut JNIEnv, &JObject) -> JResult<R>) -> JResult<R> {
    let act = activity().ok_or("activité absente")?;
    with_env(|env| f(env, act.as_obj()))
}

pub fn jstring<'a>(env: &mut JNIEnv<'a>, s: &str) -> JResult<JString<'a>> {
    Ok(jtry!(env, env.new_string(s)))
}

pub fn rust_string(env: &mut JNIEnv, s: &JObject) -> Option<String> {
    if s.is_null() {
        return None;
    }
    let js: &JString = s.into();
    env.get_string(js).ok().map(|s| s.into())
}

/// `obj.toString()`.
pub fn to_string(env: &mut JNIEnv, obj: &JObject) -> Option<String> {
    if obj.is_null() {
        return None;
    }
    let s = env.call_method(obj, "toString", "()Ljava/lang/String;", &[]).ok()?.l().ok()?;
    rust_string(env, &s)
}

// ------------------------------------------------------------------- UI thread

static RUN_ON_UI: Mutex<Option<HashMap<i64, Box<dyn FnOnce(&mut JNIEnv) + Send>>>> = Mutex::new(None);
static NEXT_RUN: AtomicI32 = AtomicI32::new(1);

/// Posts `f` on Android's UI thread (`Activity.runOnUiThread` with a generated
/// `NativeRunnable`).
pub fn run_on_ui(f: impl FnOnce(&mut JNIEnv) + Send + 'static) -> JResult<()> {
    let handle = NEXT_RUN.fetch_add(1, Ordering::Relaxed) as i64;
    RUN_ON_UI.lock().unwrap().get_or_insert_with(HashMap::new).insert(handle, Box::new(f));
    let cls = class(jclasses::NATIVE_RUNNABLE.name).ok_or("NativeRunnable absente")?;
    with_activity(|env, act| {
        let cls: &jni::objects::JClass = cls.as_obj().into();
        let r = jtry!(env, env.new_object(cls, "(J)V", &[JValue::Long(handle)]));
        jtry!(env, env.call_method(act, "runOnUiThread", "(Ljava/lang/Runnable;)V", &[JValue::Object(&r)]));
        Ok(())
    })
}

pub(crate) fn take_ui_task(handle: i64) -> Option<Box<dyn FnOnce(&mut JNIEnv) + Send>> {
    RUN_ON_UI.lock().unwrap().as_mut()?.remove(&handle)
}

// ------------------------------------------------------------------- activity results

/// Result of `startActivityForResult`: result code and the data intent's URIs (one or many).
#[derive(Clone, Debug, Default)]
pub struct ActivityResult {
    pub ok: bool,
    pub uris: Vec<String>,
}

type ResultCb = Box<dyn FnOnce(ActivityResult) + Send>;
static RESULTS: Mutex<Option<HashMap<i32, ResultCb>>> = Mutex::new(None);
static NEXT_REQUEST: AtomicI32 = AtomicI32::new(0x4e00);

/// Builds an intent on the UI thread.
pub type IntentBuilder = Box<dyn for<'a> FnOnce(&mut JNIEnv<'a>) -> JResult<JObject<'a>> + Send>;

/// Starts `intent` for a result; `cb` runs on the Slint event loop.
pub fn start_for_result(build: IntentBuilder, cb: impl FnOnce(ActivityResult) + Send + 'static) -> JResult<()> {
    let code = NEXT_REQUEST.fetch_add(1, Ordering::Relaxed) & 0xffff;
    RESULTS.lock().unwrap().get_or_insert_with(HashMap::new).insert(code, Box::new(cb));
    run_on_ui(move |env| {
        let r: JResult<()> = (|| {
            let intent = build(env)?;
            let act = activity().ok_or("activité absente")?;
            jtry!(env, env.call_method(act.as_obj(), "startActivityForResult", "(Landroid/content/Intent;I)V", &[JValue::Object(&intent), JValue::Int(code)]));
            Ok(())
        })();
        if let Err(e) = r {
            log::error!("startActivityForResult : {e}");
            if let Some(cb) = RESULTS.lock().unwrap().as_mut().and_then(|m| m.remove(&code)) {
                let _ = slint::invoke_from_event_loop(move || cb(ActivityResult::default()));
            }
        }
    })
}

pub(crate) fn deliver_result(code: i32, result: ActivityResult) {
    let cb = RESULTS.lock().unwrap().as_mut().and_then(|m| m.remove(&code));
    match cb {
        Some(cb) => {
            let _ = slint::invoke_from_event_loop(move || cb(result));
        }
        None => log::warn!("résultat d'activité sans demande ({code})"),
    }
}

// ------------------------------------------------------------------- permissions

type PermCb = Box<dyn FnOnce(bool) + Send>;
static PERMS: Mutex<Option<HashMap<i32, PermCb>>> = Mutex::new(None);

pub const RECORD_AUDIO: &str = "android.permission.RECORD_AUDIO";
pub const POST_NOTIFICATIONS: &str = "android.permission.POST_NOTIFICATIONS";

pub fn sdk_int() -> i32 {
    static SDK: OnceLock<i32> = OnceLock::new();
    *SDK.get_or_init(|| with_env(|env| Ok(jtry!(env, env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")).i().unwrap_or(0))).unwrap_or(0))
}

/// `checkSelfPermission(p) == PERMISSION_GRANTED`.
pub fn has_permission(p: &str) -> bool {
    with_activity(|env, act| {
        let s = jstring(env, p)?;
        Ok(jtry!(env, env.call_method(act, "checkSelfPermission", "(Ljava/lang/String;)I", &[JValue::Object(&s)])).i().unwrap_or(-1) == 0)
    })
    .unwrap_or(false)
}

/// Requests runtime permissions; `cb(first granted)` runs on the Slint event loop.
pub fn request_permissions(perms: &[&str], cb: impl FnOnce(bool) + Send + 'static) {
    let code = NEXT_REQUEST.fetch_add(1, Ordering::Relaxed) & 0xffff;
    PERMS.lock().unwrap().get_or_insert_with(HashMap::new).insert(code, Box::new(cb));
    let perms: Vec<String> = perms.iter().map(|s| s.to_string()).collect();
    let r = run_on_ui(move |env| {
        let r: JResult<()> = (|| {
            let arr = jtry!(env, env.new_object_array(perms.len() as i32, "java/lang/String", JObject::null()));
            for (i, p) in perms.iter().enumerate() {
                let s = jstring(env, p)?;
                jtry!(env, env.set_object_array_element(&arr, i as i32, s));
            }
            let act = activity().ok_or("activité absente")?;
            jtry!(env, env.call_method(act.as_obj(), "requestPermissions", "([Ljava/lang/String;I)V", &[JValue::Object(&arr), JValue::Int(code)]));
            Ok(())
        })();
        if let Err(e) = r {
            log::error!("requestPermissions : {e}");
            deliver_permissions(code, false);
        }
    });
    if r.is_err() {
        deliver_permissions(code, false);
    }
}

pub(crate) fn deliver_permissions(code: i32, granted: bool) {
    if let Some(cb) = PERMS.lock().unwrap().as_mut().and_then(|m| m.remove(&code)) {
        let _ = slint::invoke_from_event_loop(move || cb(granted));
    }
}

// ------------------------------------------------------------------- intents, links

/// Intents received while running (`onNewIntent`) or at launch: (action, data URI, MIME type).
static INCOMING: Mutex<Vec<(String, String, String)>> = Mutex::new(Vec::new());

pub(crate) fn push_incoming(action: String, data: String, mime: String) {
    INCOMING.lock().unwrap().push((action, data, mime));
}

pub fn take_incoming() -> Vec<(String, String, String)> {
    std::mem::take(&mut *INCOMING.lock().unwrap())
}

/// Reads an intent: action, data URI (or `EXTRA_STREAM` for `SEND`), type.
pub fn read_intent(env: &mut JNIEnv, intent: &JObject) -> Option<(String, String, String)> {
    if intent.is_null() {
        return None;
    }
    let action = env.call_method(intent, "getAction", "()Ljava/lang/String;", &[]).ok()?.l().ok()?;
    let action = rust_string(env, &action).unwrap_or_default();
    let data = env.call_method(intent, "getData", "()Landroid/net/Uri;", &[]).ok()?.l().ok()?;
    let mut uri = to_string(env, &data).unwrap_or_default();
    if uri.is_empty() && action == "android.intent.action.SEND" {
        let key = jstring(env, "android.intent.extra.STREAM").ok()?;
        if let Ok(v) = env.call_method(intent, "getParcelableExtra", "(Ljava/lang/String;)Landroid/os/Parcelable;", &[JValue::Object(&key)]) {
            if let Ok(o) = v.l() {
                uri = to_string(env, &o).unwrap_or_default();
            }
        }
    }
    let ty = env.call_method(intent, "getType", "()Ljava/lang/String;", &[]).ok()?.l().ok()?;
    let ty = rust_string(env, &ty).unwrap_or_default();
    Some((action, uri, ty))
}

/// Launch intent (`getIntent()`), read once at startup.
pub fn launch_intent() -> Option<(String, String, String)> {
    with_activity(|env, act| {
        let i = jtry!(env, env.call_method(act, "getIntent", "()Landroid/content/Intent;", &[])).l().map_err(|e| e.to_string())?;
        Ok(read_intent(env, &i))
    })
    .ok()
    .flatten()
}

/// Opens a URL in the browser (`ACTION_VIEW`).
pub fn open_url(url: &str) -> JResult<()> {
    let url = url.to_string();
    run_on_ui(move |env| {
        let r: JResult<()> = (|| {
            let s = jstring(env, &url)?;
            let uri = jtry!(env, env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&s)])).l().map_err(|e| e.to_string())?;
            let action = jstring(env, "android.intent.action.VIEW")?;
            let intent = jtry!(env, env.new_object("android/content/Intent", "(Ljava/lang/String;Landroid/net/Uri;)V", &[JValue::Object(&action), JValue::Object(&uri)]));
            let act = activity().ok_or("activité absente")?;
            jtry!(env, env.call_method(act.as_obj(), "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)]));
            Ok(())
        })();
        if let Err(e) = r {
            log::error!("ouverture du lien : {e}");
        }
    })
}

// ------------------------------------------------------------------- context data

/// `getFilesDir()` and `getCacheDir()` and `getApplicationInfo().nativeLibraryDir`.
pub fn dirs() -> JResult<(String, String, String)> {
    with_activity(|env, act| {
        let files = jtry!(env, env.call_method(act, "getFilesDir", "()Ljava/io/File;", &[])).l().map_err(|e| e.to_string())?;
        let files = to_string(env, &files).unwrap_or_default();
        let cache = jtry!(env, env.call_method(act, "getCacheDir", "()Ljava/io/File;", &[])).l().map_err(|e| e.to_string())?;
        let cache = to_string(env, &cache).unwrap_or_default();
        let info = jtry!(env, env.call_method(act, "getApplicationInfo", "()Landroid/content/pm/ApplicationInfo;", &[])).l().map_err(|e| e.to_string())?;
        let lib = jtry!(env, env.get_field(&info, "nativeLibraryDir", "Ljava/lang/String;")).l().map_err(|e| e.to_string())?;
        let lib = rust_string(env, &lib).unwrap_or_default();
        Ok((files, cache, lib))
    })
}

/// Full BCP 47 tag of the user's first locale (`LocaleList.getDefault().get(0)`).
pub fn locale_tag() -> Option<String> {
    with_env(|env| {
        let list = jtry!(env, env.call_static_method("android/os/LocaleList", "getDefault", "()Landroid/os/LocaleList;", &[])).l().map_err(|e| e.to_string())?;
        let loc = jtry!(env, env.call_method(&list, "get", "(I)Ljava/util/Locale;", &[JValue::Int(0)])).l().map_err(|e| e.to_string())?;
        let tag = jtry!(env, env.call_method(&loc, "toLanguageTag", "()Ljava/lang/String;", &[])).l().map_err(|e| e.to_string())?;
        Ok(rust_string(env, &tag))
    })
    .ok()
    .flatten()
}

/// Minutes east of UTC now (`TimeZone.getDefault().getOffset(now)`).
pub fn utc_offset_minutes() -> i32 {
    with_env(|env| {
        let tz = jtry!(env, env.call_static_method("java/util/TimeZone", "getDefault", "()Ljava/util/TimeZone;", &[])).l().map_err(|e| e.to_string())?;
        let now = jtry!(env, env.call_static_method("java/lang/System", "currentTimeMillis", "()J", &[])).j().unwrap_or(0);
        let off = jtry!(env, env.call_method(&tz, "getOffset", "(J)I", &[JValue::Long(now)])).i().unwrap_or(0);
        Ok(off / 60_000)
    })
    .unwrap_or(0)
}

/// IANA name of the local time zone.
pub fn timezone_name() -> String {
    with_env(|env| {
        let tz = jtry!(env, env.call_static_method("java/util/TimeZone", "getDefault", "()Ljava/util/TimeZone;", &[])).l().map_err(|e| e.to_string())?;
        let id = jtry!(env, env.call_method(&tz, "getID", "()Ljava/lang/String;", &[])).l().map_err(|e| e.to_string())?;
        Ok(rust_string(env, &id).unwrap_or_default())
    })
    .unwrap_or_default()
}

/// Whether an accessibility service with touch exploration (TalkBack) is on, and the list of
/// enabled services (`Settings.Secure.enabled_accessibility_services`).
pub fn accessibility_state() -> (bool, String) {
    with_activity(|env, act| {
        let name = jstring(env, "accessibility")?;
        let am = jtry!(env, env.call_method(act, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])).l().map_err(|e| e.to_string())?;
        let touch = jtry!(env, env.call_method(&am, "isTouchExplorationEnabled", "()Z", &[])).z().unwrap_or(false);
        let cr = jtry!(env, env.call_method(act, "getContentResolver", "()Landroid/content/ContentResolver;", &[])).l().map_err(|e| e.to_string())?;
        let key = jstring(env, "enabled_accessibility_services")?;
        let v = jtry!(env, env.call_static_method("android/provider/Settings$Secure", "getString", "(Landroid/content/ContentResolver;Ljava/lang/String;)Ljava/lang/String;", &[JValue::Object(&cr), JValue::Object(&key)])).l().map_err(|e| e.to_string())?;
        Ok((touch, rust_string(env, &v).unwrap_or_default()))
    })
    .unwrap_or((false, String::new()))
}

/// The window's decor view (host of the accessibility tree).
pub fn decor_view<'a>(env: &mut JNIEnv<'a>, act: &JObject) -> JResult<JObject<'a>> {
    let w = jtry!(env, env.call_method(act, "getWindow", "()Landroid/view/Window;", &[])).l().map_err(|e| e.to_string())?;
    Ok(jtry!(env, env.call_method(&w, "getDecorView", "()Landroid/view/View;", &[])).l().map_err(|e| e.to_string())?)
}

/// Converts a Java `String[]` to Rust.
pub fn string_array(env: &mut JNIEnv, arr: &JObjectArray) -> Vec<String> {
    if arr.is_null() {
        return Vec::new();
    }
    let n = env.get_array_length(arr).unwrap_or(0);
    let mut out = Vec::new();
    for i in 0..n {
        if let Ok(o) = env.get_object_array_element(arr, i) {
            if let Some(s) = rust_string(env, &o) {
                out.push(s);
            }
        }
    }
    out
}

/// Short toast-like log line in logcat and on stderr.
pub fn trace(msg: &str) {
    log::info!("{msg}");
}

/// System bar and cutout insets of the window (physical px: left, top, right, bottom).
pub fn system_insets() -> Option<(i32, i32, i32, i32)> {
    with_activity(|env, act| {
        let view = decor_view(env, act)?;
        let wi = jtry!(env, env.call_method(&view, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])).l().map_err(|e| e.to_string())?;
        if wi.is_null() {
            return Ok(None);
        }
        let ins = if sdk_int() >= 30 {
            let bars = jtry!(env, env.call_static_method("android/view/WindowInsets$Type", "systemBars", "()I", &[])).i().unwrap_or(0);
            let cut = jtry!(env, env.call_static_method("android/view/WindowInsets$Type", "displayCutout", "()I", &[])).i().unwrap_or(0);
            let ime = jtry!(env, env.call_static_method("android/view/WindowInsets$Type", "ime", "()I", &[])).i().unwrap_or(0);
            jtry!(env, env.call_method(&wi, "getInsets", "(I)Landroid/graphics/Insets;", &[JValue::Int(bars | cut | ime)])).l().map_err(|e| e.to_string())?
        } else {
            jtry!(env, env.call_method(&wi, "getSystemWindowInsets", "()Landroid/graphics/Insets;", &[])).l().map_err(|e| e.to_string())?
        };
        let f = |env: &mut JNIEnv, name: &str| env.get_field(&ins, name, "I").and_then(|v| v.i()).unwrap_or(0);
        Ok(Some((f(env, "left"), f(env, "top"), f(env, "right"), f(env, "bottom"))))
    })
    .ok()
    .flatten()
}

/// Restarts the input method on the focused view. The editor's hidden text field forwards each
/// committed text to the canvas and empties itself; Slint updates the IME's `Editable` but does
/// not restart it, so keyboards that keep their own composing state (Gboard) would resend old
/// text. A restart after each commit keeps them in step.
pub fn restart_ime() {
    let _ = run_on_ui(|env| {
        let r: JResult<()> = (|| {
            let act = activity().ok_or("activité absente")?;
            let view = jtry!(env, env.call_method(act.as_obj(), "getCurrentFocus", "()Landroid/view/View;", &[])).l().map_err(|e| e.to_string())?;
            if view.is_null() {
                return Ok(());
            }
            let name = jstring(env, "input_method")?;
            let imm = jtry!(env, env.call_method(act.as_obj(), "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])).l().map_err(|e| e.to_string())?;
            jtry!(env, env.call_method(&imm, "restartInput", "(Landroid/view/View;)V", &[JValue::Object(&view)]));
            Ok(())
        })();
        if let Err(e) = r {
            log::warn!("IME : {e}");
        }
    });
}

/// Plain text to the clipboard (`ClipboardManager.setPrimaryClip`).
pub fn set_clipboard(text: &str) {
    let text = text.to_string();
    let _ = run_on_ui(move |env| {
        let r: JResult<()> = (|| {
            let act = activity().ok_or("activité absente")?;
            let name = jstring(env, "clipboard")?;
            let cm = jtry!(env, env.call_method(act.as_obj(), "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])).l().map_err(|e| e.to_string())?;
            let label = jstring(env, "Dowze Note")?;
            let t = jstring(env, &text)?;
            let clip = jtry!(env, env.call_static_method("android/content/ClipData", "newPlainText", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;", &[JValue::Object(&label), JValue::Object(&t)])).l().map_err(|e| e.to_string())?;
            jtry!(env, env.call_method(&cm, "setPrimaryClip", "(Landroid/content/ClipData;)V", &[JValue::Object(&clip)]));
            Ok(())
        })();
        if let Err(e) = r {
            log::warn!("presse-papiers : {e}");
        }
    });
}

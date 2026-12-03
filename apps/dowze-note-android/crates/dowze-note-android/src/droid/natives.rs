//! Native methods of the generated classes, registered in `JNI_OnLoad`.
//!
//! `JNI_OnLoad` runs when a generated class's static initializer calls `System.loadLibrary`
//! (before `NativeActivity.onCreate`, or at process start for the provider), so `FindClass`
//! sees the application class loader.

use std::collections::HashMap;
use std::ffi::c_void;

use jni::objects::{JIntArray, JObject, JObjectArray, JString, JValue};
use jni::sys::{jboolean, jint, jlong, JNI_VERSION_1_6};
use jni::{JNIEnv, JavaVM, NativeMethod};

use super::jclasses::{self, ClassSpec, CLASSES};
use super::{rust_string, to_string, ActivityResult};

/// Entry point of the library for the JVM.
#[no_mangle]
pub extern "system" fn JNI_OnLoad(vm: *mut jni::sys::JavaVM, _reserved: *mut c_void) -> jint {
    let Ok(vm) = (unsafe { JavaVM::from_raw(vm) }) else { return JNI_VERSION_1_6 };
    crate::init_logging();
    if let Ok(mut env) = vm.get_env() {
        let mut classes = HashMap::new();
        for c in CLASSES {
            match register(&mut env, c) {
                Ok(g) => {
                    classes.insert(c.name, g);
                }
                Err(e) => log::error!("enregistrement des méthodes natives de {} : {e}", c.name),
            }
        }
        super::set_classes(classes);
    }
    super::set_vm(vm);
    JNI_VERSION_1_6
}

fn fn_ptr(class: &ClassSpec, method: &str) -> *mut c_void {
    use jclasses::{ACTIVITY, BACK_CALLBACK, FILE_PROVIDER, NATIVE_RUNNABLE, RECORDING_SERVICE};
    match (class.name, method) {
        (n, "onActivityResult") if n == ACTIVITY.name => activity_result as *mut c_void,
        (n, "onRequestPermissionsResult") if n == ACTIVITY.name => permissions_result as *mut c_void,
        (n, "onNewIntent") if n == ACTIVITY.name => new_intent as *mut c_void,
        (n, "onStartCommand") if n == RECORDING_SERVICE.name => service_start as *mut c_void,
        (n, "onBind") if n == RECORDING_SERVICE.name => service_bind as *mut c_void,
        (n, "onDestroy") if n == RECORDING_SERVICE.name => service_destroy as *mut c_void,
        (n, "query") if n == FILE_PROVIDER.name => provider_query as *mut c_void,
        (n, "getType") if n == FILE_PROVIDER.name => provider_type as *mut c_void,
        (n, "insert") if n == FILE_PROVIDER.name => provider_insert as *mut c_void,
        (n, "delete") if n == FILE_PROVIDER.name => provider_delete as *mut c_void,
        (n, "update") if n == FILE_PROVIDER.name => provider_update as *mut c_void,
        (n, "openFile") if n == FILE_PROVIDER.name => provider_open as *mut c_void,
        (n, "run") if n == NATIVE_RUNNABLE.name => runnable_run as *mut c_void,
        (n, "onBackInvoked") if n == BACK_CALLBACK.name => back_invoked as *mut c_void,
        _ => std::ptr::null_mut(),
    }
}

fn register(env: &mut JNIEnv, c: &ClassSpec) -> Result<jni::objects::GlobalRef, String> {
    let cls = env.find_class(c.name).map_err(|e| super::jerr(env, e))?;
    let methods: Vec<NativeMethod> = c
        .natives()
        .map(|m| {
            let p = fn_ptr(c, m.name);
            assert!(!p.is_null(), "méthode native sans implémentation : {}.{}", c.name, m.name);
            NativeMethod { name: m.name.into(), sig: m.jni_signature().into(), fn_ptr: p }
        })
        .collect();
    env.register_native_methods(&cls, &methods).map_err(|e| super::jerr(env, e))?;
    env.new_global_ref(cls).map_err(|e| e.to_string())
}

// ------------------------------------------------------------------- DowzeNoteActivity

extern "system" fn activity_result<'l>(mut env: JNIEnv<'l>, _this: JObject<'l>, request: jint, result: jint, data: JObject<'l>) {
    let mut uris = Vec::new();
    if !data.is_null() {
        if let Ok(u) = env.call_method(&data, "getData", "()Landroid/net/Uri;", &[]).and_then(|v| v.l()) {
            if let Some(s) = to_string(&mut env, &u) {
                uris.push(s);
            }
        }
        // Multiple selection: ClipData.
        if let Ok(clip) = env.call_method(&data, "getClipData", "()Landroid/content/ClipData;", &[]).and_then(|v| v.l()) {
            if !clip.is_null() {
                let n = env.call_method(&clip, "getItemCount", "()I", &[]).and_then(|v| v.i()).unwrap_or(0);
                for i in 0..n {
                    let Ok(item) = env.call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[JValue::Int(i)]).and_then(|v| v.l()) else { continue };
                    let Ok(u) = env.call_method(&item, "getUri", "()Landroid/net/Uri;", &[]).and_then(|v| v.l()) else { continue };
                    if let Some(s) = to_string(&mut env, &u) {
                        if !uris.contains(&s) {
                            uris.push(s);
                        }
                    }
                }
            }
        }
    }
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    // Keep access to picked documents across restarts (import, export targets).
    for u in &uris {
        super::saf::persist_permission(&mut env, u);
    }
    super::deliver_result(request, ActivityResult { ok: result == -1, uris });
}

extern "system" fn permissions_result<'l>(mut env: JNIEnv<'l>, _this: JObject<'l>, code: jint, _perms: JObjectArray<'l>, grants: JIntArray<'l>) {
    let mut first = [-1i32; 1];
    let n = if grants.is_null() { 0 } else { env.get_array_length(&grants).unwrap_or(0) };
    if n > 0 {
        let _ = env.get_int_array_region(&grants, 0, &mut first);
    }
    super::deliver_permissions(code, n > 0 && first[0] == 0);
}

extern "system" fn new_intent<'l>(mut env: JNIEnv<'l>, this: JObject<'l>, intent: JObject<'l>) {
    // Keep getIntent() current, as Activity.onNewIntent's documentation recommends.
    let _ = env.call_method(&this, "setIntent", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)]);
    if let Some((action, data, ty)) = super::read_intent(&mut env, &intent) {
        super::push_incoming(action, data, ty);
        let _ = slint::invoke_from_event_loop(crate::app::on_incoming);
    }
}

// ------------------------------------------------------------------- RecordingService

extern "system" fn service_start<'l>(mut env: JNIEnv<'l>, this: JObject<'l>, _intent: JObject<'l>, _flags: jint, _id: jint) -> jint {
    if let Err(e) = super::service::start_foreground(&mut env, &this) {
        log::error!("service d'enregistrement : {e}");
    }
    2 // START_NOT_STICKY: never restarted without the app (the library would not be loaded).
}

extern "system" fn service_bind<'l>(_env: JNIEnv<'l>, _this: JObject<'l>, _intent: JObject<'l>) -> jni::sys::jobject {
    std::ptr::null_mut()
}

extern "system" fn service_destroy<'l>(_env: JNIEnv<'l>, _this: JObject<'l>) {
    super::service::destroyed();
}

// ------------------------------------------------------------------- FileProvider

/// File served for a `content://dev.dowzenote.android.files/<name>` URI: `<cache>/shared/<name>`.
fn provider_file(env: &mut JNIEnv, this: &JObject, uri: &JObject) -> Option<(std::path::PathBuf, String)> {
    let name = env.call_method(uri, "getLastPathSegment", "()Ljava/lang/String;", &[]).ok()?.l().ok()?;
    let name = rust_string(env, &name)?;
    if name.contains('/') || name.starts_with('.') {
        return None;
    }
    let ctx = env.call_method(this, "getContext", "()Landroid/content/Context;", &[]).ok()?.l().ok()?;
    let cache = env.call_method(&ctx, "getCacheDir", "()Ljava/io/File;", &[]).ok()?.l().ok()?;
    let cache = to_string(env, &cache)?;
    let p = std::path::Path::new(&cache).join("shared").join(&name);
    p.exists().then_some((p, name))
}

extern "system" fn provider_query<'l>(mut env: JNIEnv<'l>, this: JObject<'l>, uri: JObject<'l>, _proj: JObjectArray<'l>, _sel: JString<'l>, _args: JObjectArray<'l>, _sort: JString<'l>) -> jni::sys::jobject {
    let r: Result<JObject, jni::errors::Error> = (|| {
        let Some((path, name)) = provider_file(&mut env, &this, &uri) else { return Ok(JObject::null()) };
        let cols = env.new_object_array(2, "java/lang/String", JObject::null())?;
        let c0 = env.new_string("_display_name")?;
        let c1 = env.new_string("_size")?;
        env.set_object_array_element(&cols, 0, c0)?;
        env.set_object_array_element(&cols, 1, c1)?;
        let cursor = env.new_object("android/database/MatrixCursor", "([Ljava/lang/String;)V", &[JValue::Object(&cols)])?;
        let row = env.new_object_array(2, "java/lang/Object", JObject::null())?;
        let n = env.new_string(&name)?;
        env.set_object_array_element(&row, 0, n)?;
        let size = std::fs::metadata(&path).map(|m| m.len() as i64).unwrap_or(0);
        let size = env.new_object("java/lang/Long", "(J)V", &[JValue::Long(size)])?;
        env.set_object_array_element(&row, 1, size)?;
        env.call_method(&cursor, "addRow", "([Ljava/lang/Object;)V", &[JValue::Object(&row)])?;
        Ok(cursor)
    })();
    match r {
        Ok(c) => c.into_raw(),
        Err(e) => {
            super::jerr(&mut env, e);
            std::ptr::null_mut()
        }
    }
}

extern "system" fn provider_type<'l>(mut env: JNIEnv<'l>, this: JObject<'l>, uri: JObject<'l>) -> jni::sys::jobject {
    let Some((_, name)) = provider_file(&mut env, &this, &uri) else { return std::ptr::null_mut() };
    let mime = dowze_note_android_core::mime::of_extension(&dowze_note_android_core::mime::extension(&name).unwrap_or_default());
    env.new_string(mime).map(|s| JObject::from(s).into_raw()).unwrap_or(std::ptr::null_mut())
}

extern "system" fn provider_insert<'l>(_env: JNIEnv<'l>, _this: JObject<'l>, _uri: JObject<'l>, _values: JObject<'l>) -> jni::sys::jobject {
    std::ptr::null_mut()
}

extern "system" fn provider_delete<'l>(_env: JNIEnv<'l>, _this: JObject<'l>, _uri: JObject<'l>, _sel: JString<'l>, _args: JObjectArray<'l>) -> jint {
    0
}

extern "system" fn provider_update<'l>(_env: JNIEnv<'l>, _this: JObject<'l>, _uri: JObject<'l>, _values: JObject<'l>, _sel: JString<'l>, _args: JObjectArray<'l>) -> jint {
    0
}

extern "system" fn provider_open<'l>(mut env: JNIEnv<'l>, this: JObject<'l>, uri: JObject<'l>, _mode: JString<'l>) -> jni::sys::jobject {
    let r: Result<JObject, jni::errors::Error> = (|| {
        let Some((path, _)) = provider_file(&mut env, &this, &uri) else { return Ok(JObject::null()) };
        let p = env.new_string(path.to_string_lossy())?;
        let file = env.new_object("java/io/File", "(Ljava/lang/String;)V", &[JValue::Object(&p)])?;
        // MODE_READ_ONLY
        env.call_static_method("android/os/ParcelFileDescriptor", "open", "(Ljava/io/File;I)Landroid/os/ParcelFileDescriptor;", &[JValue::Object(&file), JValue::Int(0x1000_0000)])?.l()
    })();
    match r {
        Ok(o) => o.into_raw(),
        Err(e) => {
            super::jerr(&mut env, e);
            std::ptr::null_mut()
        }
    }
}

// ------------------------------------------------------------------- NativeRunnable

extern "system" fn runnable_run<'l>(mut env: JNIEnv<'l>, this: JObject<'l>) {
    let handle: jlong = env.get_field(&this, "handle", "J").and_then(|v| v.j()).unwrap_or(0);
    if let Some(task) = super::take_ui_task(handle) {
        task(&mut env);
    }
}

// ------------------------------------------------------------------- BackCallback

extern "system" fn back_invoked<'l>(_env: JNIEnv<'l>, _this: JObject<'l>) {
    let _ = slint::invoke_from_event_loop(|| {
        crate::app::system_back();
    });
}

#[allow(dead_code)]
fn _unused(_: jboolean) {}

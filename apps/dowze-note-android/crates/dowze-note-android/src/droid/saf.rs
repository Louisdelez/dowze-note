//! Storage Access Framework (document picker, creating a document), reading and writing
//! `content://` URIs through file descriptors, and the share sheet.

use std::io::{Read, Write};
use std::os::fd::FromRawFd;

use jni::objects::{JObject, JValue};
use jni::JNIEnv;

use super::{activity, jstring, jtry, rust_string, start_for_result, with_activity, JResult};

const FLAG_GRANT_READ: i32 = 0x1;
const FLAG_GRANT_WRITE: i32 = 0x2;

fn parse_uri<'a>(env: &mut JNIEnv<'a>, uri: &str) -> JResult<JObject<'a>> {
    let s = jstring(env, uri)?;
    Ok(jtry!(env, env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&s)])).l().map_err(|e| e.to_string())?)
}

fn resolver<'a>(env: &mut JNIEnv<'a>, ctx: &JObject) -> JResult<JObject<'a>> {
    Ok(jtry!(env, env.call_method(ctx, "getContentResolver", "()Landroid/content/ContentResolver;", &[])).l().map_err(|e| e.to_string())?)
}

/// Keeps access to a picked document (`takePersistableUriPermission`); ignored when the
/// provider does not offer it.
pub fn persist_permission(env: &mut JNIEnv, uri: &str) {
    let Some(act) = activity() else { return };
    let r: JResult<()> = (|| {
        let u = parse_uri(env, uri)?;
        let cr = resolver(env, act.as_obj())?;
        jtry!(env, env.call_method(&cr, "takePersistableUriPermission", "(Landroid/net/Uri;I)V", &[JValue::Object(&u), JValue::Int(FLAG_GRANT_READ)]));
        Ok(())
    })();
    if r.is_err() && env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

/// `ACTION_OPEN_DOCUMENT`: picks one or more documents; `cb(uris)` on the Slint loop.
pub fn open_documents(mimes: &[&str], multiple: bool, cb: impl FnOnce(Vec<String>) + Send + 'static) -> JResult<()> {
    let mimes: Vec<String> = mimes.iter().map(|s| s.to_string()).collect();
    start_for_result(
        Box::new(move |env: &mut JNIEnv<'_>| {
            let action = jstring(env, "android.intent.action.OPEN_DOCUMENT")?;
            let intent = jtry!(env, env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)]));
            let cat = jstring(env, "android.intent.category.OPENABLE")?;
            jtry!(env, env.call_method(&intent, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&cat)]));
            let any = jstring(env, "*/*")?;
            jtry!(env, env.call_method(&intent, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&any)]));
            let arr = jtry!(env, env.new_object_array(mimes.len() as i32, "java/lang/String", JObject::null()));
            for (i, m) in mimes.iter().enumerate() {
                let s = jstring(env, m)?;
                jtry!(env, env.set_object_array_element(&arr, i as i32, s));
            }
            let key = jstring(env, "android.intent.extra.MIME_TYPES")?;
            jtry!(env, env.call_method(&intent, "putExtra", "(Ljava/lang/String;[Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&key), JValue::Object(&arr)]));
            let key = jstring(env, "android.intent.extra.ALLOW_MULTIPLE")?;
            jtry!(env, env.call_method(&intent, "putExtra", "(Ljava/lang/String;Z)Landroid/content/Intent;", &[JValue::Object(&key), JValue::Bool(multiple as u8)]));
            Ok(intent)
        }),
        move |r| cb(if r.ok { r.uris } else { Vec::new() }),
    )
}

/// `ACTION_CREATE_DOCUMENT`: asks where to save `name`; `cb(uri)` on the Slint loop.
pub fn create_document(name: &str, mime: &str, cb: impl FnOnce(Option<String>) + Send + 'static) -> JResult<()> {
    let (name, mime) = (name.to_string(), mime.to_string());
    start_for_result(
        Box::new(move |env: &mut JNIEnv<'_>| {
            let action = jstring(env, "android.intent.action.CREATE_DOCUMENT")?;
            let intent = jtry!(env, env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)]));
            let cat = jstring(env, "android.intent.category.OPENABLE")?;
            jtry!(env, env.call_method(&intent, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&cat)]));
            let ty = jstring(env, &mime)?;
            jtry!(env, env.call_method(&intent, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&ty)]));
            let key = jstring(env, "android.intent.extra.TITLE")?;
            let v = jstring(env, &name)?;
            jtry!(env, env.call_method(&intent, "putExtra", "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&key), JValue::Object(&v)]));
            Ok(intent)
        }),
        move |r| cb(r.ok.then(|| r.uris.into_iter().next()).flatten()),
    )
}

/// Opens a file descriptor on a URI (`"r"`, `"wt"`) and takes ownership of it.
fn open_fd(uri: &str, mode: &str) -> JResult<std::fs::File> {
    with_activity(|env, act| {
        let u = parse_uri(env, uri)?;
        let cr = resolver(env, act)?;
        let m = jstring(env, mode)?;
        let pfd = jtry!(env, env.call_method(&cr, "openFileDescriptor", "(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;", &[JValue::Object(&u), JValue::Object(&m)])).l().map_err(|e| e.to_string())?;
        if pfd.is_null() {
            return Err(format!("{uri} : aucun descripteur"));
        }
        let fd = jtry!(env, env.call_method(&pfd, "detachFd", "()I", &[])).i().map_err(|e| e.to_string())?;
        if fd < 0 {
            return Err(format!("{uri} : descripteur invalide"));
        }
        // SAFETY: detachFd transfers ownership of the descriptor to us.
        Ok(unsafe { std::fs::File::from_raw_fd(fd) })
    })
}

/// Display name of a document (`OpenableColumns.DISPLAY_NAME`), else the last path segment.
pub fn display_name(uri: &str) -> String {
    let r = with_activity(|env, act| {
        let u = parse_uri(env, uri)?;
        let cr = resolver(env, act)?;
        let cursor = jtry!(
            env,
            env.call_method(&cr, "query", "(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;", &[JValue::Object(&u), JValue::Object(&JObject::null()), JValue::Object(&JObject::null()), JValue::Object(&JObject::null()), JValue::Object(&JObject::null())])
        )
        .l()
        .map_err(|e| e.to_string())?;
        if cursor.is_null() {
            return Ok(None);
        }
        let mut name = None;
        if jtry!(env, env.call_method(&cursor, "moveToFirst", "()Z", &[])).z().unwrap_or(false) {
            let col = jstring(env, "_display_name")?;
            let i = jtry!(env, env.call_method(&cursor, "getColumnIndex", "(Ljava/lang/String;)I", &[JValue::Object(&col)])).i().unwrap_or(-1);
            if i >= 0 {
                let s = jtry!(env, env.call_method(&cursor, "getString", "(I)Ljava/lang/String;", &[JValue::Int(i)])).l().map_err(|e| e.to_string())?;
                name = rust_string(env, &s);
            }
        }
        let _ = env.call_method(&cursor, "close", "()V", &[]);
        Ok(name)
    });
    r.ok().flatten().unwrap_or_else(|| uri.rsplit('/').next().unwrap_or("document").replace("%20", " "))
}

/// Reads a whole document.
pub fn read_uri(uri: &str) -> JResult<(String, Vec<u8>)> {
    let name = display_name(uri);
    let mut f = open_fd(uri, "r")?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok((name, buf))
}

/// Writes (truncates) a document.
pub fn write_uri(uri: &str, bytes: &[u8]) -> JResult<()> {
    let mut f = open_fd(uri, "wt").or_else(|_| open_fd(uri, "w"))?;
    f.write_all(bytes).map_err(|e| e.to_string())?;
    f.flush().map_err(|e| e.to_string())
}

/// Share sheet (`ACTION_SEND` through `Intent.createChooser`) for bytes saved as
/// `<cache>/shared/<name>` and served by the generated `FileProvider`.
pub fn share_bytes(name: &str, bytes: &[u8], cache_dir: &std::path::Path) -> JResult<()> {
    let safe: String = name.chars().map(|c| if c == '/' || c == '\\' || c.is_control() { '_' } else { c }).collect();
    let safe = safe.trim_start_matches('.').to_string();
    let dir = cache_dir.join("shared");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(&safe), bytes).map_err(|e| e.to_string())?;
    let mime = dowze_note_android_core::mime::of_extension(&dowze_note_android_core::mime::extension(&safe).unwrap_or_default()).to_string();
    let uri = format!("content://{}/{}", super::jclasses::FILE_AUTHORITY, safe.replace(' ', "%20"));
    super::run_on_ui(move |env| {
        let r: JResult<()> = (|| {
            let action = jstring(env, "android.intent.action.SEND")?;
            let intent = jtry!(env, env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)]));
            let ty = jstring(env, &mime)?;
            jtry!(env, env.call_method(&intent, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&ty)]));
            let u = parse_uri(env, &uri)?;
            let key = jstring(env, "android.intent.extra.STREAM")?;
            jtry!(env, env.call_method(&intent, "putExtra", "(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;", &[JValue::Object(&key), JValue::Object(&u)]));
            // ClipData carries the URI grant to the chosen app.
            let label = jstring(env, "Dowze Note")?;
            let clip = jtry!(env, env.call_static_method("android/content/ClipData", "newRawUri", "(Ljava/lang/CharSequence;Landroid/net/Uri;)Landroid/content/ClipData;", &[JValue::Object(&label), JValue::Object(&u)])).l().map_err(|e| e.to_string())?;
            jtry!(env, env.call_method(&intent, "setClipData", "(Landroid/content/ClipData;)V", &[JValue::Object(&clip)]));
            jtry!(env, env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(FLAG_GRANT_READ)]));
            let title = jstring(env, "Partager")?;
            let chooser = jtry!(env, env.call_static_method("android/content/Intent", "createChooser", "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;", &[JValue::Object(&intent), JValue::Object(&title)])).l().map_err(|e| e.to_string())?;
            let act = activity().ok_or("activité absente")?;
            jtry!(env, env.call_method(act.as_obj(), "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&chooser)]));
            Ok(())
        })();
        if let Err(e) = r {
            log::error!("partage : {e}");
        }
    })
}

#[allow(dead_code)]
const _WRITE: i32 = FLAG_GRANT_WRITE;

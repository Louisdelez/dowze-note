//! Foreground service of type `microphone` (generated class `RecordingService`, bodies in
//! Rust): keeps a recording going when Dowze Note is in the background, as Android 9+ requires,
//! with the ongoing notification Android 14+ requires for `FOREGROUND_SERVICE_MICROPHONE`.

use std::sync::atomic::{AtomicBool, Ordering};

use jni::objects::{JClass, JObject, JValue};
use jni::JNIEnv;

use super::jclasses::{ACTIVITY, RECORDING_SERVICE};
use super::{class, jstring, jtry, with_activity, JResult};

static RUNNING: AtomicBool = AtomicBool::new(false);
const CHANNEL: &str = "dowze-note-recording";
const NOTIFICATION_ID: i32 = 0x0e7c;
/// `ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE`.
const TYPE_MICROPHONE: i32 = 128;

pub fn running() -> bool {
    RUNNING.load(Ordering::Relaxed)
}

fn service_intent<'a>(env: &mut JNIEnv<'a>, ctx: &JObject) -> JResult<JObject<'a>> {
    let cls = class(RECORDING_SERVICE.name).ok_or("RecordingService absente")?;
    let cls: &JClass = cls.as_obj().into();
    Ok(jtry!(env, env.new_object("android/content/Intent", "(Landroid/content/Context;Ljava/lang/Class;)V", &[JValue::Object(ctx), JValue::Object(cls)])))
}

/// Starts the service (call when a recording starts).
pub fn start() -> JResult<()> {
    if running() {
        return Ok(());
    }
    with_activity(|env, act| {
        let i = service_intent(env, act)?;
        jtry!(env, env.call_method(act, "startForegroundService", "(Landroid/content/Intent;)Landroid/content/ComponentName;", &[JValue::Object(&i)]));
        RUNNING.store(true, Ordering::Relaxed);
        Ok(())
    })
}

/// Stops the service (call when the recording stops).
pub fn stop() -> JResult<()> {
    if !running() {
        return Ok(());
    }
    RUNNING.store(false, Ordering::Relaxed);
    with_activity(|env, act| {
        let i = service_intent(env, act)?;
        jtry!(env, env.call_method(act, "stopService", "(Landroid/content/Intent;)Z", &[JValue::Object(&i)]));
        Ok(())
    })
}

/// `onStartCommand`: channel, notification, `startForeground`.
pub fn start_foreground(env: &mut JNIEnv, service: &JObject) -> JResult<()> {
    let name = jstring(env, "notification")?;
    let nm = jtry!(env, env.call_method(service, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])).l().map_err(|e| e.to_string())?;
    let id = jstring(env, CHANNEL)?;
    let label = jstring(env, "Enregistrement")?;
    let channel = jtry!(env, env.new_object("android/app/NotificationChannel", "(Ljava/lang/String;Ljava/lang/CharSequence;I)V", &[JValue::Object(&id), JValue::Object(&label), JValue::Int(2)]));
    jtry!(env, env.call_method(&nm, "createNotificationChannel", "(Landroid/app/NotificationChannel;)V", &[JValue::Object(&channel)]));
    let b = jtry!(env, env.new_object("android/app/Notification$Builder", "(Landroid/content/Context;Ljava/lang/String;)V", &[JValue::Object(service), JValue::Object(&id)]));
    let title = jstring(env, "Dowze Note")?;
    let text = jstring(env, "Enregistrement en cours")?;
    jtry!(env, env.call_method(&b, "setContentTitle", "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;", &[JValue::Object(&title)]));
    jtry!(env, env.call_method(&b, "setContentText", "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;", &[JValue::Object(&text)]));
    let icon = jtry!(env, env.get_static_field("android/R$drawable", "ic_btn_speak_now", "I")).i().unwrap_or(0);
    jtry!(env, env.call_method(&b, "setSmallIcon", "(I)Landroid/app/Notification$Builder;", &[JValue::Int(icon)]));
    jtry!(env, env.call_method(&b, "setOngoing", "(Z)Landroid/app/Notification$Builder;", &[JValue::Bool(1)]));
    // Tapping the notification brings Dowze Note back.
    if let Some(cls) = class(ACTIVITY.name) {
        let cls: &JClass = cls.as_obj().into();
        let open = jtry!(env, env.new_object("android/content/Intent", "(Landroid/content/Context;Ljava/lang/Class;)V", &[JValue::Object(service), JValue::Object(cls)]));
        // FLAG_IMMUTABLE | FLAG_UPDATE_CURRENT
        let pi = jtry!(env, env.call_static_method("android/app/PendingIntent", "getActivity", "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;", &[JValue::Object(service), JValue::Int(0), JValue::Object(&open), JValue::Int(0x0400_0000 | 0x0800_0000)])).l().map_err(|e| e.to_string())?;
        jtry!(env, env.call_method(&b, "setContentIntent", "(Landroid/app/PendingIntent;)Landroid/app/Notification$Builder;", &[JValue::Object(&pi)]));
    }
    let n = jtry!(env, env.call_method(&b, "build", "()Landroid/app/Notification;", &[])).l().map_err(|e| e.to_string())?;
    if super::sdk_int() >= 29 {
        jtry!(env, env.call_method(service, "startForeground", "(ILandroid/app/Notification;I)V", &[JValue::Int(NOTIFICATION_ID), JValue::Object(&n), JValue::Int(TYPE_MICROPHONE)]));
    } else {
        jtry!(env, env.call_method(service, "startForeground", "(ILandroid/app/Notification;)V", &[JValue::Int(NOTIFICATION_ID), JValue::Object(&n)]));
    }
    RUNNING.store(true, Ordering::Relaxed);
    log::info!("service d'enregistrement au premier plan");
    Ok(())
}

pub fn destroyed() {
    RUNNING.store(false, Ordering::Relaxed);
    log::info!("service d'enregistrement arrêté");
}

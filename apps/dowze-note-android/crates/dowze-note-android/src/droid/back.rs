//! Predictive back (Android 13+): the generated `BackCallback` is registered on the activity's
//! `OnBackInvokedDispatcher` only while Dowze Note has something to go back to; otherwise the system
//! handles Back (predictive animation to the home screen). Older versions: key hook (`input`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use jni::objects::{GlobalRef, JClass, JValue};

use super::jclasses::BACK_CALLBACK;
use super::{activity, class, run_on_ui, sdk_int};

static REGISTERED: AtomicBool = AtomicBool::new(false);
static CALLBACK: Mutex<Option<GlobalRef>> = Mutex::new(None);

/// Registers or unregisters the callback (no-op below API 33 or when unchanged).
pub fn set_wanted(wanted: bool) {
    if sdk_int() < 33 || REGISTERED.swap(wanted, Ordering::Relaxed) == wanted {
        return;
    }
    let _ = run_on_ui(move |env| {
        let r: Result<(), String> = (|| {
            let act = activity().ok_or("activité absente")?;
            let dispatcher = env.call_method(act.as_obj(), "getOnBackInvokedDispatcher", "()Landroid/window/OnBackInvokedDispatcher;", &[]).and_then(|v| v.l()).map_err(|e| super::jerr(env, e))?;
            let mut slot = CALLBACK.lock().unwrap();
            if slot.is_none() {
                let cls = class(BACK_CALLBACK.name).ok_or("BackCallback absente")?;
                let cls: &JClass = cls.as_obj().into();
                let cb = env.new_object(cls, "()V", &[]).map_err(|e| super::jerr(env, e))?;
                *slot = Some(env.new_global_ref(cb).map_err(|e| e.to_string())?);
            }
            let cb = slot.as_ref().unwrap();
            if wanted {
                // PRIORITY_DEFAULT
                env.call_method(&dispatcher, "registerOnBackInvokedCallback", "(ILandroid/window/OnBackInvokedCallback;)V", &[JValue::Int(0), JValue::Object(cb.as_obj())]).map_err(|e| super::jerr(env, e))?;
            } else {
                env.call_method(&dispatcher, "unregisterOnBackInvokedCallback", "(Landroid/window/OnBackInvokedCallback;)V", &[JValue::Object(cb.as_obj())]).map_err(|e| super::jerr(env, e))?;
            }
            Ok(())
        })();
        match r {
            Ok(()) => log::debug!("retour prédictif : rappel {}", if wanted { "enregistré" } else { "retiré" }),
            Err(e) => log::error!("retour prédictif : {e}"),
        }
    });
}

/// After an activity recreation, the new activity has no callback.
pub fn reset() {
    REGISTERED.store(false, Ordering::Relaxed);
}

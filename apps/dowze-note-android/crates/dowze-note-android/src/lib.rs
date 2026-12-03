//! Dowze Note for Android — a 100 % Rust shell.
//!
//! * UI: Slint 1.18 (Skia on wgpu) on `android-activity`'s `NativeActivity`, with the desktop
//!   `.slint` screens inside a mobile window (`ui/mobile.slint`);
//! * page: `nb-render` through `nb_app::canvas::CanvasView` into a wgpu texture shared with Slint
//!   (Vulkan, or GLES when the device has no usable Vulkan driver — wgpu's fallback);
//! * stylus: raw `MotionEvent`s through a hook in Slint's backend (`input`);
//! * TalkBack: Slint element tree → AccessKit → `accesskit_android` (`a11y`);
//! * Android services over JNI (`droid`): document picker and creation (Storage Access
//!   Framework), share sheet, permissions, foreground recording service, locale, links — the
//!   few Java classes Android requires are generated as DEX bytecode by `xtask` (crate `dexgen`)
//!   from `dowze_note_android_core::jclasses`, with every method body in Rust.

slint::include_modules!();

pub mod a11y;
pub mod app;
mod audio;
mod files;
#[cfg(feature = "recognize")]
mod graph;
#[cfg(feature = "recognize")]
mod recognize;
mod study;
#[cfg(feature = "transcribe")]
mod transcribe;
pub mod input;
mod wire;

#[cfg(target_os = "android")]
pub mod droid;

/// Logcat logger (tag `dowze-note`), once.
pub fn init_logging() {
    #[cfg(target_os = "android")]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            // Debug logs only in debug builds, when the test flag file exists.
            let debug = cfg!(any(debug_assertions, feature = "test-hooks")) && std::path::Path::new("/data/local/tmp/dowze-note-debug").exists();
            android_logger::init_once(android_logger::Config::default().with_tag("dowze-note").with_max_level(if debug { log::LevelFilter::Debug } else { log::LevelFilter::Info }));
            std::panic::set_hook(Box::new(|info| {
                log::error!("panique : {info}");
            }));
        });
    }
}

// ----------------------------------------------------------------- platform shims
// Android implementations (JNI); on the host they report "unavailable" so that the crate and
// its UI type-check with `cargo check` on the development machine.

#[cfg(target_os = "android")]
mod platform {
    use super::droid;

    pub fn pick_documents(mimes: &[&str], multiple: bool, cb: impl FnOnce(Vec<String>) + Send + 'static) -> Result<(), String> {
        droid::saf::open_documents(mimes, multiple, cb)
    }
    pub fn read_document(uri: &str) -> Result<(String, Vec<u8>), String> {
        if let Some(path) = uri.strip_prefix("file://") {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            return Ok((path.rsplit('/').next().unwrap_or("document").to_string(), bytes));
        }
        droid::saf::read_uri(uri)
    }
    pub fn create_document(name: &str, mime: &str, cb: impl FnOnce(Option<String>) + Send + 'static) -> Result<(), String> {
        droid::saf::create_document(name, mime, cb)
    }
    pub fn write_document(uri: &str, bytes: &[u8]) -> Result<(), String> {
        droid::saf::write_uri(uri, bytes)
    }
    pub fn share_bytes(name: &str, bytes: &[u8], cache: &std::path::Path) -> Result<(), String> {
        droid::saf::share_bytes(name, bytes, cache)
    }
    pub fn has_mic_permission() -> bool {
        droid::has_permission(droid::RECORD_AUDIO)
    }
    pub fn request_mic_permission(cb: impl FnOnce(bool) + Send + 'static) {
        let mut perms = vec![droid::RECORD_AUDIO];
        if droid::sdk_int() >= 33 {
            perms.push(droid::POST_NOTIFICATIONS);
        }
        droid::request_permissions(&perms, cb);
    }
    pub fn service_running() -> bool {
        droid::service::running()
    }
    pub fn service_start() {
        if let Err(e) = droid::service::start() {
            log::error!("service d'enregistrement : {e}");
        }
    }
    pub fn service_stop() {
        if let Err(e) = droid::service::stop() {
            log::error!("arrêt du service d'enregistrement : {e}");
        }
    }
    pub fn a11y_state() -> (bool, String) {
        droid::accessibility_state()
    }
    pub fn droid_open_url(url: &str) -> Result<(), String> {
        droid::open_url(url)
    }
    pub fn set_clipboard(text: &str) {
        droid::set_clipboard(text);
    }
}

#[cfg(not(target_os = "android"))]
mod platform {
    const NA: &str = "disponible sur Android seulement";
    pub fn pick_documents(_: &[&str], _: bool, _: impl FnOnce(Vec<String>) + Send + 'static) -> Result<(), String> {
        Err(NA.into())
    }
    pub fn read_document(uri: &str) -> Result<(String, Vec<u8>), String> {
        let bytes = std::fs::read(uri).map_err(|e| e.to_string())?;
        Ok((uri.rsplit('/').next().unwrap_or("document").to_string(), bytes))
    }
    pub fn create_document(_: &str, _: &str, _: impl FnOnce(Option<String>) + Send + 'static) -> Result<(), String> {
        Err(NA.into())
    }
    pub fn write_document(uri: &str, bytes: &[u8]) -> Result<(), String> {
        std::fs::write(uri, bytes).map_err(|e| e.to_string())
    }
    pub fn share_bytes(_: &str, _: &[u8], _: &std::path::Path) -> Result<(), String> {
        Err(NA.into())
    }
    pub fn has_mic_permission() -> bool {
        true
    }
    pub fn request_mic_permission(cb: impl FnOnce(bool) + Send + 'static) {
        cb(true)
    }
    pub fn service_running() -> bool {
        false
    }
    pub fn service_start() {}
    pub fn service_stop() {}
    pub fn a11y_state() -> (bool, String) {
        (false, String::new())
    }
    pub fn droid_open_url(_: &str) -> Result<(), String> {
        Err(NA.into())
    }
    pub fn set_clipboard(_: &str) {}
}

pub use platform::*;

// ----------------------------------------------------------------- entry point

/// Translations of the shared `.slint` screens (`Tr` global): nb-i18n catalogues.
pub fn install_tr(g: &Tr) {
    fn arg(s: &slint::SharedString) -> nb_app::i18n::Arg {
        match s.parse::<f64>() {
            Ok(n) => nb_app::i18n::Arg::Num(n),
            Err(_) => nb_app::i18n::Arg::Str(s.to_string()),
        }
    }
    g.on_lookup(|key| nb_app::i18n::t(&key).into());
    g.on_lookup_args(|key, a, b, c| nb_app::i18n::t_args(&key, &[("a", arg(&a)), ("b", arg(&b)), ("c", arg(&c))]).into());
    g.set_rev(g.get_rev().max(0));
}

/// The app's private folders are unavailable: error screen (nothing is written anywhere else).
#[cfg(target_os = "android")]
fn storage_error(app: slint::android::AndroidApp, e: &str) {
    use slint::ComponentHandle;
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(w) = MobileWindow::new() else { return };
    install_tr(&w.global::<Tr>());
    let d = w.global::<Droid>();
    d.set_sheet_title("Stockage indisponible".into());
    d.set_sheet_text(format!("Dowze Note ne peut pas ouvrir ses dossiers privés ({e}). Rien n'a été enregistré. Redémarrez l'appareil ou libérez de l'espace, puis relancez Dowze Note.").into());
    d.set_sheet("error".into());
    d.on_close_sheet(|| {
        let _ = slint::quit_event_loop();
    });
    let _ = w.show();
    let _ = slint::run_event_loop();
}

/// Android emulator (`ro.kernel.qemu` / `ro.boot.qemu` = 1, or ranchu hardware).
#[cfg(target_os = "android")]
fn is_emulator() -> bool {
    let prop = |name: &str| -> String {
        let mut buf = [0u8; 92];
        let n = unsafe { libc::__system_property_get(std::ffi::CString::new(name).unwrap().as_ptr(), buf.as_mut_ptr() as *mut libc::c_char) };
        String::from_utf8_lossy(&buf[..n.max(0) as usize]).into_owned()
    };
    prop("ro.kernel.qemu") == "1" || prop("ro.boot.qemu") == "1" || prop("ro.hardware") == "ranchu"
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    use slint::ComponentHandle;
    init_logging();
    log::info!("Dowze Note {} : démarrage", env!("CARGO_PKG_VERSION"));
    // JVM (already known from JNI_OnLoad) and activity.
    if droid::vm().is_none() {
        if let Ok(vm) = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) } {
            droid::set_vm(vm);
        }
    }
    let _ = droid::with_env(|env| {
        let act = unsafe { jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        droid::set_activity(env, &act);
        std::mem::forget(act); // owned by NativeActivity
        Ok(())
    });
    // Private storage of the app: without it nothing can be saved — an error screen, no
    // fallback location.
    let (files, cache, libdir) = match droid::dirs() {
        Ok(d) => d,
        Err(e) => {
            log::error!("dossiers de l'application : {e}");
            storage_error(app, &e);
            return;
        }
    };
    let (files, cache) = (std::path::PathBuf::from(files), std::path::PathBuf::from(cache));
    let cache_for_app = cache.clone();
    // pdfium ships in the APK's native library directory.
    if !libdir.is_empty() {
        std::env::set_var("PDFIUM_DYNAMIC_LIB_PATH", &libdir);
    }
    std::env::set_var("HOME", &files);
    std::env::set_var("TMPDIR", &cache);
    // Language: saved choice, else the system's (LocaleList), else AConfiguration.
    let tag = std::fs::read_to_string(files.join("language")).ok().filter(|s| !s.trim().is_empty()).or_else(droid::locale_tag).unwrap_or_else(|| {
        let c = app.config();
        dowze_note_android_core::locale::from_config(&c.language().unwrap_or_default(), &c.country().unwrap_or_default())
    });
    let got = nb_app::i18n::set_locale(&dowze_note_android_core::locale::normalize(&tag));
    log::info!("langue : {tag} → {got}");
    nb_app::library::set_utc_offset_minutes(droid::utc_offset_minutes());

    let listener = |ev: &slint::android::android_activity::PollEvent<'_>| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        if let PollEvent::Main(m) = ev {
            match m {
                MainEvent::Resume { .. } | MainEvent::GainedFocus => {
                    let (touch, _) = droid::accessibility_state();
                    a11y::TOUCH_EXPLORATION.store(touch, std::sync::atomic::Ordering::Relaxed);
                }
                MainEvent::ConfigChanged { .. } => {
                    // Locale changed in the system settings (unless the user picked one in Dowze Note).
                    if let Some(app) = app::app() {
                        let saved = app.try_borrow().map(|a| a.data_dir.join("language").exists()).unwrap_or(true);
                        if !saved {
                            if let Some(tag) = droid::locale_tag() {
                                nb_app::i18n::set_locale(&dowze_note_android_core::locale::normalize(&tag));
                                if let Ok(mut a) = app.try_borrow_mut() {
                                    let _ = a.lib.reload();
                                    a.push_all();
                                }
                            }
                        }
                    }
                }
                MainEvent::SaveState { .. } | MainEvent::Pause => {
                    if let Some(app) = app::app() {
                        if let Ok(mut a) = app.try_borrow_mut() {
                            a.after_edit();
                        }
                    }
                }
                _ => {}
            }
        }
    };
    if let Err(e) = slint::android::init_with_event_listener(app.clone(), listener) {
        log::error!("Slint : {e}");
        return;
    }
    // Graphics backend: wgpu on Vulkan (Skia on wgpu does not support GL: `<files>/gpu` = "gl"
    // is kept for future Slint versions). On the emulator (gfxstream Vulkan on an Intel Mac
    // host), multisampled pipelines hang in vkCreateGraphicsPipelines: no MSAA there.
    let gl = std::fs::read_to_string(files.join("gpu")).map(|s| s.trim() == "gl").unwrap_or(false);
    app::set_msaa(4);
    let _ = is_emulator();
    {
        let mut settings = slint::wgpu_30::WGPUSettings::default();
        if gl {
            settings.backends = slint::wgpu_30::wgpu::Backends::GL;
        }
        // No shader debug info: with it, naga writes `OpSource WGSL` (source language 10), which
        // the emulator's gfxstream SPIR-V validator rejects — and vkCreateGraphicsPipelines
        // never returns (observed with nb-render's pipelines). Debug builds enable it by default.
        settings.instance_flags.remove(slint::wgpu_30::wgpu::InstanceFlags::DEBUG);
        match i_slint_backend_android_activity::request_wgpu_30(slint::wgpu_30::WGPUConfiguration::Automatic(settings)) {
            Ok(()) => log::info!("rendu : wgpu {}", if gl { "GLES" } else { "Vulkan, sans informations de débogage des shaders" }),
            Err(e) => log::error!("configuration wgpu : {e}"),
        }
    }
    let window = match MobileWindow::new() {
        Ok(w) => w,
        Err(e) => {
            log::error!("fenêtre : {e}");
            return;
        }
    };
    install_tr(&window.global::<Tr>());
    input::install();
    droid::back::reset();
    match app::start(&window, files.clone(), cache_for_app) {
        Ok(_) => {}
        Err(e) => log::error!("démarrage : {e}"),
    }
    // Recognition models: hosting set at build time (`DOWZE_NOTE_MODELS_BASE`); debug builds can copy
    // them from /data/local/tmp/dowze-note-models (pushed with adb) instead.
    if let Some(base) = option_env!("DOWZE_NOTE_MODELS_BASE") {
        std::env::set_var("DOWZE_NOTE_MODELS_BASE", base);
    }
    #[cfg(any(debug_assertions, feature = "test-hooks"))]
    if std::path::Path::new("/data/local/tmp/dowze-note-models").is_dir() {
        std::env::set_var("DOWZE_NOTE_MODELS_SRC", "/data/local/tmp/dowze-note-models");
    }
    audio::init(&files);
    #[cfg(feature = "transcribe")]
    transcribe::init(&cache);
    #[cfg(feature = "recognize")]
    recognize::init(&cache);
    a11y::install(&window);
    let (touch, services) = droid::accessibility_state();
    a11y::TOUCH_EXPLORATION.store(touch, std::sync::atomic::Ordering::Relaxed);
    log::info!("accessibilité : exploration tactile {touch}, services « {services} »");
    if let Some((action, data, mime)) = droid::launch_intent() {
        if action != "android.intent.action.MAIN" && !data.is_empty() {
            droid::push_incoming(action, data, mime);
            slint::Timer::single_shot(std::time::Duration::from_millis(300), app::on_incoming);
        }
    }
    if let Err(e) = window.show() {
        log::error!("affichage : {e}");
    }
    if let Err(e) = slint::run_event_loop() {
        log::error!("boucle : {e}");
    }
    log::info!("Dowze Note : fin de la boucle");
}

//! # Dowze Note — coquille Web / PWA
//!
//! Coquille DOM écrite en Rust (Dioxus web) autour du canevas wasm/wgpu (`nb-render`), selon
//! `docs/adr/ADR-001-interface.md` (option « B-Web »). Toute la logique des écrans vient de
//! `nb-app` (contrôleurs bibliothèque et éditeur) ; ce crate ne fait que l'affichage, les
//! entrées de la plateforme (PointerEvent, clavier, IME, fichiers) et la persistance web
//! (IndexedDB via `nb-store`, un seul onglet écrivain). Voir `README.md`.

mod account;
mod audio;
mod billing;
#[cfg(feature = "calendar")]
mod calendar;
#[cfg(not(feature = "calendar"))]
#[path = "stubs/calendar.rs"]
mod calendar;
mod canvas;
#[cfg(feature = "audio")]
mod capture;
mod a11y;
mod core;
mod engines;
mod fonts;
mod hooks;
mod io;
mod keys;
mod locale;
#[cfg(feature = "learn")]
mod learn;
#[cfg(not(feature = "learn"))]
#[path = "stubs/learn.rs"]
mod learn;
mod net;
mod pdfimport;
mod pdfworker;
mod persist;
mod present;
mod recognize;
mod services;
mod stats;
mod text;
#[cfg(feature = "audio")]
mod transcribe;
#[cfg(feature = "audio")]
mod live;
mod ui;
mod util;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let _ = console_log::init_with_level(log::Level::Info);
    util::mark("dowze-note-wasm-start");
    wasm_bindgen_futures::spawn_local(async {
        if let Err(e) = boot().await {
            log::error!("démarrage : {e}");
            if let Some(b) = util::by_id("boot") {
                b.set_inner_html(&format!("<div class=\"boot-error\"><h1>Dowze Note ne peut pas démarrer</h1><p>{}</p><p>Vérifiez que le stockage du site (IndexedDB) n'est pas bloqué (navigation privée ?).</p></div>", e.replace('<', "&lt;")));
            }
        }
    });
}

async fn boot() -> Result<(), String> {
    let t0 = util::perf_now();
    // Paquet de polices `latin` en parallèle (le repli inclus a les mêmes chasses : rien
    // n'attend).
    fonts::install();
    // Catalogues de la langue (et des replis en, fr) avant de monter l'interface.
    let lang = locale::apply(&locale::requested()).await;
    log::info!("langue {lang} ({:?}) en {:.0} ms", nb_app::i18n::catalog_state(), util::perf_now() - t0);
    let p = persist::Persist::open().await?;
    let lib = nb_app::LibraryController::new(p.server.client()).map_err(|e| e.to_string())?;
    log::info!("stockage ouvert en {:.0} ms ({} notes, écrivain : {})", util::perf_now() - t0, lib.view_count(), p.writer.get());
    core::install(core::Core::new(lib));
    p.set_on_change(|| {
        let _ = core::try_with(|c| {
            c.lib.poll();
            let _ = c.lib.reload();
            if let Some(s) = c.session.as_mut() {
                s.read_only = !crate::persist::get().map(|p| p.writer.get()).unwrap_or(true);
            }
        });
        core::refresh();
    });
    keys::install();
    io::install_drop();
    engines::install();
    hooks::install();
    account::handle_callback();
    audio::install();
    // Services du serveur et reconnaissance (modules lourds chargés à la demande).
    billing::install();
    billing::handle_return();
    calendar::install();
    calendar::handle_return();
    learn::install();
    recognize::install();
    billing::expose_hooks();
    calendar::expose_hooks();
    learn::expose_hooks();
    recognize::expose_hooks();
    a11y::install();
    #[cfg(feature = "audio")]
    transcribe::expose_hooks();
    #[cfg(feature = "audio")]
    {
        live::install();
        live::expose_hooks();
    }
    // Mesures : mémoire linéaire du wasm (octets).
    let mem = Closure::<dyn Fn() -> f64>::new(|| {
        wasm_bindgen::memory().dyn_into::<js_sys::WebAssembly::Memory>().map(|m| m.buffer().dyn_into::<js_sys::ArrayBuffer>().map(|b| b.byte_length() as f64).unwrap_or(0.0)).unwrap_or(0.0)
    });
    util::expose("wasmMemory", mem.as_ref());
    mem.forget();
    let fs = Closure::<dyn Fn() -> String>::new(fonts::state_json);
    util::expose("fontsState", fs.as_ref());
    fs.forget();
    io::install_update_listener();
    // Grammaires de coloration des blocs de code : chargées après le démarrage (hors du wasm
    // principal, voir patches/two-face), avant toute mise en page de code dans la pratique.
    wasm_bindgen_futures::spawn_local(async {
        let p = util::window().fetch_with_str("syntaxes.bin");
        if let Ok(r) = wasm_bindgen_futures::JsFuture::from(p).await {
            let r: web_sys::Response = r.unchecked_into();
            if let Ok(f) = r.array_buffer().map(wasm_bindgen_futures::JsFuture::from) {
                if let Ok(b) = f.await {
                    two_face::syntax::provide(js_sys::Uint8Array::new(&b).to_vec());
                }
            }
        }
    });
    util::mark("dowze-note-core-ready");
    dioxus::web::launch::launch_cfg(ui::App, dioxus::web::Config::new().rootname("main"));
    Ok(())
}

/// Petit raccourci pour le journal de démarrage.
trait ViewCount {
    fn view_count(&self) -> usize;
}
impl<S: nb_app::store::LibraryStore> ViewCount for nb_app::LibraryController<S> {
    fn view_count(&self) -> usize {
        self.store.notes(&Default::default(), Default::default()).map(|v| v.len()).unwrap_or(0)
    }
}

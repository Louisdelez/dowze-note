//! Spike S2 : canevas wgpu + entrées stylet (macOS et web). Voir README.md.

pub mod canvas;
pub mod doc;
pub mod record;
pub mod shell;
pub mod stats;
pub mod tools;

#[cfg(not(target_arch = "wasm32"))]
pub mod bench;
#[cfg(not(target_arch = "wasm32"))]
pub mod golden;
#[cfg(not(target_arch = "wasm32"))]
pub mod golden_features;
#[cfg(target_os = "ios")]
pub mod ios_input;
#[cfg(target_arch = "wasm32")]
pub mod web_input;

/// Point d'entrée web.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn web_main() {
    console_error_panic_hook::set_once();
    let _ = console_log::init_with_level(log::Level::Info);
    let query = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    let opts = shell::Options { vsync: true, direct: query.contains("direct"), stress: query.contains("stress"), force_webgl: query.contains("webgl"), auto_replay: query.contains("replay"), quit_after_s: 0.0 };
    shell::run(opts);
}

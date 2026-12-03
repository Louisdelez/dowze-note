//! Dowze Note — application de prise de notes manuscrites, audio et PDF.
//! Une seule base de code Rust (Dioxus) pour macOS, Windows, Linux, Android,
//! iOS, le Web et la PWA.

#![allow(non_snake_case)]

mod import;
mod platform;
mod state;
mod ui;

use dioxus::prelude::*;
use state::{AppState, Modal, View};

const MAIN_CSS: Asset = asset!("/assets/main.css");
const ICON: Asset = asset!("/assets/icon.svg");

fn main() {
    #[cfg(all(feature = "desktop", not(any(target_os = "android", target_os = "ios"))))]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        let cfg = Config::new()
            .with_window(
                WindowBuilder::new()
                    .with_title("Dowze Note")
                    .with_inner_size(LogicalSize::new(1320.0, 880.0))
                    .with_min_inner_size(LogicalSize::new(420.0, 520.0)),
            )
            .with_data_directory(platform::data_dir().join("webview"))
            .with_background_color((246, 245, 242, 255));
        dioxus::LaunchBuilder::new().with_cfg(cfg).launch(App);
        return;
    }
    #[allow(unreachable_code)]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let app = use_context_provider(AppState::new);

    // Chargement initial de la bibliothèque + zoom adapté à l'écran.
    use_future(move || async move {
        let mut app = app;
        let lib = platform::load_library().await;
        app.lib.set(lib);
        let vw = platform::viewport_width().await;
        app.sidebar_open.set(vw > 760.0);
        app.zoom.set(((vw - 48.0) / 612.0).clamp(0.5, 1.5));
        app.loaded.set(true);
    });

    let theme = match app.lib.read().settings.dark_mode {
        Some(true) => "theme-dark",
        Some(false) => "theme-light",
        None => "",
    };

    rsx! {
        document::Title { "Dowze Note" }
        document::Link { rel: "icon", href: ICON }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover, user-scalable=no" }
        document::Meta { name: "theme-color", content: "#1f5fd1" }
        document::Stylesheet { href: MAIN_CSS }
        div {
            class: "app {theme}",
            tabindex: "0",
            onkeydown: move |e| ui::shortcuts::handle_key(app, e),
            if !*app.loaded.read() {
                div { class: "splash", div { class: "splash-logo", "Dowze Note" } div { class: "spinner" } }
            } else {
                match *app.view.read() {
                    View::Library => rsx! { ui::library::LibraryView {} },
                    View::Editor => rsx! { ui::editor::EditorView {} },
                }
            }
            if app.modal.read().is_some() {
                ui::modals::ModalHost {}
            }
            if let Some(t) = app.toast.read().clone() {
                div { class: "toast", onclick: move |_| { let mut a = app; a.toast.set(None); }, "{t}" }
            }
        }
    }
}

#[allow(dead_code)]
fn open_modal(mut app: AppState, m: Modal) {
    app.modal.set(Some(m));
}

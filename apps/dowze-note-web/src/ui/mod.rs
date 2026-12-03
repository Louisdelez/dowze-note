//! Coquille DOM (Dioxus web) : écrans, modales, popovers, toasts. Tout l'état vit dans
//! [`crate::core`] ; un signal de révision redessine l'interface après chaque action.

use dioxus::prelude::*;
use futures_util::StreamExt;

use crate::core::{self, with, Screen};

pub mod dialogs;
pub mod editor;
pub mod extras;
pub mod find;
pub mod icons;
pub mod library;
pub mod pages;
pub mod settings;
pub mod study;
pub mod toolbox;

pub use icons::Icon;

/// Révision de l'état (lire ce signal abonne le composant aux changements).
#[derive(Clone, Copy)]
pub struct Rev(pub Signal<u64>);

pub fn use_rev() -> u64 {
    let r = use_context::<Rev>();
    (r.0)()
}

#[component]
pub fn App() -> Element {
    let mut rev = use_signal(|| 0u64);
    use_context_provider(|| Rev(rev));
    use_hook(move || {
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<()>();
        core::set_refresh_sender(tx);
        spawn(async move {
            while rx.next().await.is_some() {
                while let Ok(()) = rx.try_recv() {}
                let t0 = crate::util::perf_now();
                rev += 1;
                // Mesure du rendu Dioxus déclenché (journalisé s'il est lent).
                crate::util::set_timeout(0, move || {
                    let dt = crate::util::perf_now() - t0;
                    if dt > 50.0 {
                        log::warn!("rendu de l'interface lent : {dt:.0} ms");
                    }
                });
            }
        });
        crate::util::mark("dowze-note-ui-mounted");
    });
    let _ = rev();
    let (screen, dark, has_modal, busy, ro, update_ready, persist_err) = with(|c| {
        (c.screen, c.dark(), c.ui.modal.is_some(), c.busy.clone(), c.read_only(), c.update_ready, crate::persist::get().and_then(|p| p.error.borrow().clone()))
    });
    // Couche ouverte (fenêtre, menu, panneau modal) : le focus revient à son origine.
    let layer = with(|c| {
        let m = c.ui.modal.as_ref().map(|m| format!("{m:?}").chars().take(24).collect::<String>()).unwrap_or_default();
        let p = c.ui.popover.as_ref().map(|p| format!("{p:?}")).unwrap_or_default();
        format!("{m}{p}{}{}{}{}", if crate::calendar::is_open() { "cal" } else { "" }, if crate::billing::paywall_open() { "pay" } else { "" }, if crate::recognize::graph_open() { "graph" } else { "" }, if crate::a11y::help_open() { "help" } else { "" })
    });
    crate::a11y::track_layer(layer);
    // Thème appliqué à la racine du document (variables CSS).
    use_effect(move || {
        let _ = rev();
        let dark = with(|c| c.dark());
        if let Some(h) = crate::util::document().document_element() {
            let _ = h.set_attribute("data-theme", if dark { "dark" } else { "light" });
        }
        // Thème retenu pour le prochain démarrage (évite un flash avant le wasm).
        if let Ok(Some(ls)) = crate::util::window().local_storage() {
            let t = with(|c| match c.lib.prefs.theme { nb_app::types::Theme::Dark => "\"dark\"", nb_app::types::Theme::Light => "\"light\"", nb_app::types::Theme::System => "null" });
            let _ = ls.set_item("dowzeNote.theme", t);
        }
        crate::canvas::apply_theme();
    });
    rsx! {
        div { class: "app", "data-screen": match screen { Screen::Welcome => "welcome", Screen::Library => "library", Screen::Editor => "editor" }, "data-dark": "{dark}",
            if screen != Screen::Welcome {
                header { class: "skip-wrap", a { class: "skip-link", href: "#", onclick: move |e: MouseEvent| { e.prevent_default(); crate::util::focus_later(if screen == Screen::Editor { "ink" } else { "lib-main" }); },
                    {crate::util::t("web-a11y-aller-contenu")}
                } }
            }
            if ro {
                div { class: "banner warn", role: "status",
                    Icon { name: "info" }
                    span { {crate::util::t("web-app-encre-ouverte-autre-onglet")} }
                    button { class: "btn small", onclick: move |_| { if let Some(p) = crate::persist::get() { p.take_over(); } }, {crate::util::t("web-app-utiliser-ici")} }
                }
            }
            if let Some(e) = persist_err {
                div { class: "banner danger", role: "alert",
                    Icon { name: "info" }
                    span { {crate::util::tf("web-app-enregistrement-impossible", &[("e", e.to_string())])} }
                    button { class: "btn small", onclick: move |_| { if let Some(p) = crate::persist::get() { p.flush_now(); } }, {crate::util::t("web-calendar-reessayer")} }
                }
            }
            if update_ready {
                div { class: "banner info", role: "status",
                    Icon { name: "download" }
                    span { {crate::util::t("web-app-nouvelle-version-encre-prete")} }
                    button { class: "btn small primary", onclick: move |_| crate::io::apply_update(), {crate::util::t("web-app-mettre-jour")} }
                }
            }
            div { class: "screens",
                if screen == Screen::Welcome {
                    Welcome {}
                }
                library::Library { hidden: screen != Screen::Library }
                editor::Editor { hidden: screen != Screen::Editor }
            }
            if has_modal {
                dialogs::ModalHost {}
            }
            crate::billing::PaywallHost {}
            crate::calendar::CalendarHost {}
            crate::calendar::ReminderHost {}
            crate::recognize::GraphEditor {}
            crate::a11y::HelpHost {}
            Toasts {}
            if let Some(b) = busy {
                div { class: "busy", role: "status", "aria-live": "polite",
                    div { class: "spinner", "aria-hidden": "true" }
                    span { "{b}" }
                }
            }
            DropOverlay {}
        }
    }
}

#[component]
fn Welcome() -> Element {
    use_hook(|| crate::util::focus_later("welcome-start"));
    rsx! {
        section { class: "welcome", role: "dialog", "aria-modal": "true", "aria-labelledby": "welcome-title",
            div { class: "welcome-card",
                img { class: "welcome-logo", src: "icons/app-icon.svg", alt: "" }
                h1 { id: "welcome-title", {crate::util::t("web-app-bienvenue-encre")} }
                p { {crate::util::t("web-app-prenez-notes-manuscrites-annotez")} }
                ul { class: "welcome-points",
                    li { Icon { name: "pen-line" } span { {crate::util::t("web-app-ecriture-fluide-stylet-souris")} } }
                    li { Icon { name: "file-up" } span { {crate::util::t("web-app-import-pdf-images-notes")} } }
                    li { Icon { name: "hard-drive" } span { {crate::util::t("web-app-notes-restent-cet-appareil")} } }
                }
                button { id: "welcome-start", class: "btn primary large", onclick: move |_| core::finish_welcome(), {crate::util::t("web-app-commencer")} }
                p { class: "dim small", {crate::util::t("web-app-comptes-synchronisation-arriveront-avec")} }
            }
        }
    }
}

#[component]
fn Toasts() -> Element {
    let _ = use_rev();
    let t = with(|c| c.toast.clone().filter(|t| t.until > crate::util::perf_now()));
    rsx! {
        div { class: "toasts", role: "status", "aria-live": "polite",
            if let Some(t) = t {
                div { class: "toast",
                    span { "{t.text}" }
                    if let Some((label, a)) = t.action {
                        button { class: "btn small", onclick: move |_| core::toast_action_run(a), "{label}" }
                    }
                }
            }
        }
    }
}

#[component]
fn DropOverlay() -> Element {
    let _ = use_rev();
    let on = with(|c| c.drop_overlay);
    rsx! {
        if on {
            div { class: "drop-overlay", "aria-hidden": "true",
                div { class: "drop-card", Icon { name: "file-up" } span { {crate::util::t("web-app-deposez-importer-pdf-images")} } }
            }
        }
    }
}

/// Rangée de boutons gérée au clavier (flèches, Début, Fin) — barre d'outils, menus.
pub fn roving_keys(e: &KeyboardEvent, container: &str, vertical: bool) {
    use dioxus::prelude::Key;
    let k = e.key();
    let delta: i32 = match k {
        Key::ArrowRight if !vertical => 1,
        Key::ArrowLeft if !vertical => -1,
        Key::ArrowDown if vertical => 1,
        Key::ArrowUp if vertical => -1,
        Key::Home => -1000,
        Key::End => 1000,
        _ => return,
    };
    e.prevent_default();
    let Some(root) = crate::util::document().get_element_by_id(container) else { return };
    let Ok(list) = root.query_selector_all("[data-rove]:not([disabled])") else { return };
    let n = list.length() as i32;
    if n == 0 {
        return;
    }
    let active = crate::util::document().active_element();
    let mut cur = -1;
    for i in 0..n {
        if let Some(el) = list.item(i as u32) {
            if active.as_ref().map(|a| a.is_same_node(Some(&el))).unwrap_or(false) {
                cur = i;
            }
        }
    }
    let next = if delta == -1000 { 0 } else if delta == 1000 { n - 1 } else { (cur + delta).rem_euclid(n) };
    if let Some(el) = list.item(next as u32) {
        use wasm_bindgen::JsCast;
        if let Ok(h) = el.dyn_into::<web_sys::HtmlElement>() {
            let _ = h.focus();
        }
    }
}

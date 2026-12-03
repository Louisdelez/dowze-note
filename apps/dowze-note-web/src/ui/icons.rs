//! Icônes (Lucide, licence ISC, `web/icons/`) affichées par masque CSS : elles prennent la
//! couleur du texte (thèmes clair et sombre) et restent en cache hors ligne.

use dioxus::prelude::*;

#[component]
pub fn Icon(#[props(into)] name: String) -> Element {
    rsx! {
        span { class: "ic", "aria-hidden": "true", style: "--ic:url(icons/{name}.svg)" }
    }
}

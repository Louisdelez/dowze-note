//! Learn et chat absents de cette construction (fonction `learn` coupée).
use dioxus::prelude::*;
pub fn install() {}
pub fn expose_hooks() {}
pub fn configure(_url: &str, _token: &str) {}
pub fn open() {
    crate::core::toast("Learn non disponible dans cette version.");
}
pub fn is_open() -> bool {
    false
}
#[component]
pub fn LearnPanel() -> Element {
    rsx! {}
}

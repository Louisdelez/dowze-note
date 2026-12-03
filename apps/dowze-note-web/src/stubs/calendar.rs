//! Calendrier absent de cette construction (fonction `calendar` coupée).
use dioxus::prelude::*;
pub fn install() {}
pub fn handle_return() {}
pub fn expose_hooks() {}
pub fn open() {
    crate::core::toast("Calendrier non disponible dans cette version.");
}
#[component]
pub fn UpcomingCard() -> Element {
    rsx! {}
}
#[component]
pub fn CalendarHost() -> Element {
    rsx! {}
}
#[component]
pub fn ReminderHost() -> Element {
    rsx! {}
}

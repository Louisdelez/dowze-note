//! Calendrier et réunions (`nb_app::calendar`, écrans 49 et 50) côté Web :
//!
//! * « À venir » en tête de la bibliothèque, vue jour par jour, gestion des sources ;
//! * connexion Google / Microsoft par **redirection OAuth** : le serveur renvoie vers l'app
//!   (`return_to` = `<app>?calendar=connected`, préfixe autorisé par
//!   `DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES`), traité au démarrage par [`handle_return`] ;
//! * lien ICS (abonnement côté serveur), événements manuels, import de syllabus (PDF envoyé au
//!   serveur, relecture des cours et dates proposés, validation) ;
//! * carte de rappel avant un cours ou une réunion, doublée d'une notification système
//!   (Notification API) si l'utilisateur l'a permise ;
//! * « Nouvelle note pour cet événement », « Enregistrer » (note + enregistrement).
//!
//! Le contrôleur (`CalendarController`, nb-calendar et ses fuseaux chrono-tz) vit dans le module
//! chargé à la demande [`crate::services`] ; la page n'en lit que la vue (JSON) et lui transmet
//! les commandes (JSON de `CalendarCommand`). E/S : requêtes du contrôleur → exécuteur commun
//! [`crate::net::execute`] (serveur du compte, ou flux ICS externe) → `cal_http`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use crate::core;
use crate::ui::{use_rev, Icon};

// ---------------------------------------------------------------- vue (miroir de CalendarView)

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Occ {
    pub event_key: String,
    pub series_key: Option<String>,
    pub title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub all_day: bool,
    pub location: Option<String>,
    pub join_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct CalItem {
    pub occurrence: Occ,
    pub timing: String,
    pub action: Value,
    pub can_join: bool,
    pub notify: bool,
    pub minutes_until_start: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Day {
    pub day_offset: i64,
    pub label: String,
    pub items: Vec<CalItem>,
    pub no_more_today: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Conn {
    pub connection_id: String,
    pub provider: String,
    pub account_email: String,
    pub health: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Card {
    pub event_key: String,
    pub title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub minutes_until_start: i64,
    pub join_url: Option<String>,
    pub needs_consent_modal: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ClassItem {
    pub title: String,
    pub start: String,
    pub end: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct DateItem {
    pub title: String,
    pub date: String,
    pub include: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Review {
    pub course_name: String,
    pub meeting_time_line: Option<String>,
    pub classes: Vec<ClassItem>,
    pub dates: Vec<DateItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Syllabus {
    pub phase: Value,
    pub review: Option<Review>,
    pub failure: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Course {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct CourseRow {
    pub course: Course,
    pub sessions: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct IcsLink {
    pub host: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct CalendarView {
    pub connection: Value,
    pub connections: Vec<Conn>,
    pub ics: Option<IcsLink>,
    pub home: String,
    pub day: Day,
    pub upcoming: Vec<CalItem>,
    pub courses: Vec<CourseRow>,
    pub reminder: Option<Card>,
    pub syllabus: Syllabus,
    pub syncing: bool,
}

// ---------------------------------------------------------------- état de la page

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
    static NOTIFIED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    static LAST_REV: Cell<f64> = const { Cell::new(-1.0) };
    static CACHED: RefCell<Option<(CalendarView, String)>> = const { RefCell::new(None) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
}

#[wasm_bindgen(inline_js = r#"
export function tz_name() { try { return Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC"; } catch (_) { return "UTC"; } }
export function notify_permission() { try { return typeof Notification === "undefined" ? "unsupported" : Notification.permission; } catch (_) { return "unsupported"; } }
export async function notify_request() { try { return await Notification.requestPermission(); } catch (_) { return "denied"; } }
export function notify(title, body, tag) { try { const n = new Notification(title, { body, tag }); n.onclick = () => { window.focus(); n.close(); }; } catch (_) {} }
export function local_time(ms, all_day) {
  const d = new Date(ms);
  return all_day ? d.toLocaleDateString("fr-FR", { weekday: "short", day: "numeric", month: "short" }) : d.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
}
"#)]
extern "C" {
    fn tz_name() -> String;
    fn notify_permission() -> String;
    async fn notify_request() -> JsValue;
    fn notify(title: &str, body: &str, tag: &str);
    fn local_time(ms: f64, all_day: bool) -> String;
}

fn now() -> JsValue {
    JsValue::from_f64(nb_app::now_ms() as f64)
}

/// Vue courante (relue seulement après un changement du contrôleur) et son JSON brut.
fn view_raw() -> Option<(CalendarView, String)> {
    if !crate::services::ready() {
        return None;
    }
    let rev = crate::services::call("cal_revision", &[]).ok().and_then(|v| v.as_f64()).unwrap_or(-2.0);
    if LAST_REV.with(|r| r.get()) != rev || CACHED.with(|c| c.borrow().is_none()) {
        let raw = crate::services::call_str("cal_view", &[now()]).ok()?;
        let v: CalendarView = serde_json::from_str(&raw).unwrap_or_default();
        LAST_REV.with(|r| r.set(rev));
        CACHED.with(|c| *c.borrow_mut() = Some((v, raw)));
    }
    CACHED.with(|c| c.borrow().clone())
}

pub fn view() -> Option<CalendarView> {
    view_raw().map(|v| v.0)
}

/// Commande (JSON de `CalendarCommand`) ; la réponse est appliquée ici (note à ouvrir, URL…).
pub fn dispatch(cmd: Value) -> Option<Value> {
    if !crate::services::ready() {
        let c = cmd.clone();
        crate::services::ensure(move || {
            dispatch(c);
        });
        return None;
    }
    let r = crate::services::call_str("cal_dispatch", &[JsValue::from_str(&cmd.to_string()), now()]);
    match r {
        Ok(s) => {
            let v: Value = serde_json::from_str(&s).unwrap_or(Value::Null);
            apply_reply(&v);
            pump();
            core::refresh();
            Some(v)
        }
        Err(e) => {
            core::toast(format!("Calendrier : {e}"));
            None
        }
    }
}

fn apply_reply(v: &Value) {
    match v["type"].as_str().unwrap_or("") {
        "open_url" => {
            if let Some(url) = v["url"].as_str() {
                let _ = crate::util::window().location().assign(url);
            }
        }
        "note" => {
            OPEN.with(|o| o.set(false));
            if let Some(n) = v["note_id"].as_str() {
                core::open_note(n);
            }
        }
        "record" => {
            OPEN.with(|o| o.set(false));
            if let Some(n) = v["note_id"].as_str() {
                core::open_note(n);
                crate::util::set_timeout(300, crate::audio::toggle_recording);
            }
        }
        "join" => {
            if let Some(url) = v["url"].as_str() {
                let _ = crate::util::window().open_with_url_and_target(url, "_blank");
            }
        }
        "error" => core::toast(format!("Calendrier : {}", v["message"].as_str().unwrap_or_default())),
        _ => {}
    }
}

fn notice_text(n: &Value) -> String {
    match n["type"].as_str().unwrap_or("") {
        "sync_complete" => {crate::util::t("web-calendar-calendrier-synchronise")}.into(),
        "sync_failed" => {crate::util::t("web-calendar-synchronisation-calendrier-impossible")}.into(),
        "disconnect_failed" => {crate::util::t("web-calendar-deconnexion-impossible-reessayez")}.into(),
        "ics_error" => {crate::util::tf("web-calendar-lien-calendrier-refuse", &[("v0", format!("{}", n["error"]))])},
        "ics_connected" => {crate::util::tf("web-calendar-calendrier-ajoute", &[("v0", format!("{}", n["host"].as_str().unwrap_or("")))])},
        "connect_failed" => {crate::util::t("web-calendar-connexion-calendrier-impossible")}.into(),
        "microsoft_revoke_hint" => {crate::util::t("web-calendar-pensez-aussi-retirer-acces")}.into(),
        other => other.to_string(),
    }
}

/// Requêtes du contrôleur → exécuteur commun → réponses ; avis → toasts.
fn pump() {
    let reqs: Vec<Value> = crate::services::call_str("cal_requests", &[]).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let notices: Vec<Value> = crate::services::call_str("cal_notices", &[]).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    for n in notices {
        core::toast(notice_text(&n));
    }
    for r in reqs {
        wasm_bindgen_futures::spawn_local(async move {
            let h = &r["http"];
            let body: Option<Vec<u8>> = h["body"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u8).collect());
            let req = crate::net::NetRequest {
                method: h["method"].as_str().unwrap_or("GET").into(),
                path: h["path"].as_str().unwrap_or_default().into(),
                body,
                content_type: h["content_type"].as_str().map(str::to_owned),
                headers: Vec::new(),
                external: r["external"].as_bool().unwrap_or(false),
            };
            let (status, body, ct) = crate::net::execute(req).await;
            if status == 403 && crate::billing::paywall_from_response(status, &serde_json::from_slice(&body).unwrap_or_default()) {
                return;
            }
            let id = JsValue::from_f64(r["id"].as_f64().unwrap_or(0.0));
            let ct = ct.map(JsValue::from).unwrap_or(JsValue::NULL);
            let arr = js_sys::Uint8Array::from(body.as_slice());
            if let Ok(s) = crate::services::call_str("cal_http", &[id, JsValue::from(status), arr.into(), ct, now()]) {
                apply_reply(&serde_json::from_str(&s).unwrap_or(Value::Null));
            }
            pump();
            core::refresh();
        });
    }
}

/// Démarrage (et changement de compte) : le module est chargé au repos si un compte est
/// connecté (ou au premier usage), puis fuseau, serveur, rappels.
pub fn install() {
    let signed = crate::net::account().is_some_and(|(_, t)| !t.is_empty());
    if !signed && !crate::services::ready() {
        return;
    }
    crate::util::set_timeout(if crate::services::ready() { 0 } else { 1200 }, move || {
        crate::services::ensure(move || {
            dispatch(json!({ "cmd": "set_timezone", "name": tz_name() }));
            dispatch(json!({ "cmd": "set_server_enabled", "enabled": signed }));
            if !STARTED.with(|s| s.replace(true)) {
                crate::util::set_interval(30_000, reminder_tick);
                crate::util::set_timeout(2_000, reminder_tick);
            }
        });
    });
}

/// Retour de l'autorisation OAuth (`?calendar=connected[&error=…]`).
pub fn handle_return() {
    if crate::util::query_value("calendar").is_none() {
        return;
    }
    let url = crate::util::window().location().href().unwrap_or_default();
    crate::util::clean_query();
    crate::services::ensure(move || {
        // Le serveur doit être connu avant le retour.
        let signed = crate::net::account().is_some_and(|(_, t)| !t.is_empty());
        dispatch(json!({ "cmd": "set_timezone", "name": tz_name() }));
        dispatch(json!({ "cmd": "set_server_enabled", "enabled": signed }));
        dispatch(json!({ "cmd": "o_auth_returned", "url": url }));
        OPEN.with(|o| o.set(true));
        core::refresh();
    });
}

fn reminder_tick() {
    if !crate::services::ready() {
        return;
    }
    dispatch(json!({ "cmd": "reminder_tick" }));
    let Some(card) = view().and_then(|v| v.reminder) else { return };
    if notify_permission() == "granted" && NOTIFIED.with(|n| n.borrow_mut().insert(card.event_key.clone())) {
        let body = if card.minutes_until_start > 0 { crate::util::tf("web-calendar-min-ouvrez-encre-prendre", &[("minutes_until_start", card.minutes_until_start.to_string())]) } else { {crate::util::t("web-calendar-maintenant-ouvrez-encre-prendre")}.into() };
        notify(&card.title, &body, &card.event_key);
    }
}

/// Ouvre le calendrier (modale).
/// Fenêtre du calendrier ouverte (focus rendu à la fermeture, `a11y::track_layer`).
pub fn is_open() -> bool {
    OPEN.with(|o| o.get())
}

pub fn open() {
    OPEN.with(|o| o.set(true));
    core::refresh();
    crate::util::focus_first_in("cal-dialog".into());
    crate::services::ensure(|| {
        dispatch(json!({ "cmd": "refresh" }));
    });
}

fn close() {
    OPEN.with(|o| o.set(false));
    core::refresh();
}

/// Mesures et tests (`dowzeNote.calendar()`, `dowzeNote.calendarCmd(json)`).
pub fn expose_hooks() {
    let f = Closure::<dyn Fn() -> String>::new(|| view_raw().map(|v| v.1).unwrap_or_else(|| "null".into()));
    crate::util::expose("calendar", f.as_ref());
    f.forget();
    let c = Closure::<dyn Fn(String) -> String>::new(|j: String| match serde_json::from_str::<Value>(&j) {
        Ok(cmd) => format!("{:?}", dispatch(cmd)),
        Err(e) => {crate::util::tf("web-calendar-commande-illisible", &[("e", e.to_string())])},
    });
    crate::util::expose("calendarCmd", c.as_ref());
    c.forget();
}

fn when(o: &Occ) -> String {
    if o.all_day {
        {crate::util::t("web-calendar-toute-journee")}.into()
    } else {
        format!("{}–{}", local_time(o.start_ms as f64, false), local_time(o.end_ms as f64, false))
    }
}

#[component]
fn Item(item: CalItem) -> Element {
    let o = item.occurrence.clone();
    let key = o.event_key.clone();
    let badge = match item.timing.as_str() {
        "happening_now" => Some(crate::util::t("web-calendar-cours")),
        "starting_soon" => Some(crate::util::t("web-calendar-bientot")),
        "ended" => Some(crate::util::t("web-calendar-termine")),
        _ => None,
    };
    let kind = item.action["type"].as_str().unwrap_or("start_note").to_string();
    let (label, icon) = match kind.as_str() {
        "open_note" => ({crate::util::t("web-calendar-ouvrir-note")}, "notebook-pen"),
        "record" => ({crate::util::t("web-calendar-enregistrer")}, "mic"),
        _ => ({crate::util::t("web-calendar-prendre-notes")}, "pen-line"),
    };
    let note = item.action["note_id"].as_str().unwrap_or_default().to_string();
    rsx! {
        li { class: "cal-item", "data-ended": "{item.timing == \"ended\"}",
            div { class: "cal-time small", "{when(&o)}" }
            div { class: "grow",
                div { class: "cal-title", "{o.title}" if let Some(b) = badge { span { class: "chip small", "{b}" } } }
                if let Some(loc) = o.location.clone() { div { class: "small dim", "{loc}" } }
            }
            button { class: "btn small", onclick: { let key = key.clone(); move |_| {
                    match kind.as_str() {
                        "open_note" => { OPEN.with(|o| o.set(false)); core::open_note(&note); }
                        "record" => {
                            if let Some(v) = dispatch(json!({ "cmd": "new_note_for_event", "event_key": key })) {
                                if v["type"] == "note" { crate::util::set_timeout(300, crate::audio::toggle_recording); }
                            }
                        }
                        _ => { dispatch(json!({ "cmd": "new_note_for_event", "event_key": key })); }
                    }
                } },
                Icon { name: icon } span { "{label}" }
            }
            if item.can_join {
                if let Some(u) = o.join_url.clone() {
                    a { class: "btn small", href: "{u}", target: "_blank", rel: "noopener", {crate::util::t("web-calendar-rejoindre")} }
                }
            }
            button { class: "icon-btn small", "aria-pressed": "{item.notify}", title: if item.notify { crate::util::t("web-calendar-rappel-active") } else { crate::util::t("web-calendar-rappel-desactive") }, "aria-label": crate::util::t("web-calendar-rappel-avant-evenement"),
                onclick: { let g = o.series_key.clone().unwrap_or(o.event_key.clone()); let on = !item.notify; move |_| { dispatch(json!({ "cmd": "set_notify", "group_key": g, "on": on })); } },
                Icon { name: if item.notify { "bell" } else { "bell-off" } }
            }
        }
    }
}

/// Bloc « À venir » de la bibliothèque.
#[component]
pub fn UpcomingCard() -> Element {
    let _ = use_rev();
    let Some(v) = view() else { return rsx! {} };
    let items: Vec<_> = v.upcoming.iter().filter(|i| i.timing != "ended").take(4).cloned().collect();
    rsx! {
        section { class: "upcoming", "aria-labelledby": "upcoming-title",
            div { class: "row",
                h2 { id: "upcoming-title", class: "grow", Icon { name: "calendar" } span { {crate::util::t("web-calendar-venir")} } }
                button { class: "btn small", onclick: move |_| open(), {crate::util::t("web-calendar-calendrier")} }
            }
            match v.home.as_str() {
                "not_connected" => rsx! {
                    p { class: "small dim", {crate::util::t("web-calendar-connectez-calendrier-retrouver-cours")} }
                    div { class: "row",
                        button { class: "btn small primary", onclick: move |_| open(), Icon { name: "link" } span { {crate::util::t("web-calendar-connecter-calendrier")} } }
                        button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "choose_no_calendar" })); }, {crate::util::t("web-calendar-je-ai-calendrier")} }
                    }
                },
                "no_calendar" => rsx! { p { class: "small dim", {crate::util::t("web-calendar-ajoutez-cours-main-ou")} } },
                "loading" => rsx! { p { class: "small dim", role: "status", {crate::util::t("web-calendar-chargement-evenements")} } },
                "no_access" => rsx! { p { class: "small", {crate::util::t("web-calendar-encre-acces-agenda-reconnectez")} } },
                "reconnect" => rsx! { p { class: "small", {crate::util::t("web-calendar-connexion-calendrier-expire")} } button { class: "btn small", onclick: move |_| open(), {crate::util::t("web-calendar-reconnecter")} } },
                "load_failed" => rsx! { p { class: "small", {crate::util::t("web-calendar-evenements-indisponibles")} } button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "refresh" })); }, {crate::util::t("web-calendar-reessayer")} } },
                "no_events" => rsx! { p { class: "small dim", {crate::util::t("web-calendar-rien-prevu-prochains-jours")} } },
                _ => rsx! {
                    ul { class: "cal-list",
                        for it in items { Item { key: "{it.occurrence.event_key}", item: it.clone() } }
                    }
                },
            }
        }
    }
}

/// Carte de rappel (avant un cours, une réunion).
#[component]
pub fn ReminderHost() -> Element {
    let _ = use_rev();
    let Some(card) = view().and_then(|v| v.reminder) else { return rsx! {} };
    let soon = if card.minutes_until_start > 0 { crate::util::tf("web-calendar-min", &[("minutes_until_start", card.minutes_until_start.to_string())]) } else { {crate::util::t("web-calendar-maintenant")}.to_string() };
    let perm = notify_permission();
    rsx! {
        aside { class: "reminder-card", role: "alert", "aria-label": crate::util::t("web-calendar-rappel"),
            div { class: "row",
                Icon { name: "bell" }
                strong { class: "grow", "{card.title}" }
                button { class: "icon-btn small", "aria-label": crate::util::t("web-calendar-ignorer-rappel"), onclick: move |_| { dispatch(json!({ "cmd": "reminder_dismiss" })); }, Icon { name: "x" } }
            }
            p { class: "small dim", "{soon} · {local_time(card.start_ms as f64, false)}–{local_time(card.end_ms as f64, false)}" }
            if card.needs_consent_modal { p { class: "small", {crate::util::t("web-calendar-demandez-accord-participants-avant")} } }
            div { class: "row",
                button { class: "btn small primary", onclick: move |_| { dispatch(json!({ "cmd": "reminder_record" })); }, Icon { name: "mic" } span { {crate::util::t("web-calendar-enregistrer")} } }
                if card.join_url.is_some() { button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "reminder_join" })); }, {crate::util::t("web-calendar-rejoindre")} } }
                button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "reminder_mute", "reason": "no_notes_needed" })); }, {crate::util::t("web-calendar-ne-plus-prevenir")} }
            }
            if perm == "default" {
                button { class: "linkish small", onclick: move |_| { wasm_bindgen_futures::spawn_local(async { let _ = notify_request().await; core::refresh(); }); }, {crate::util::t("web-calendar-recevoir-aussi-notification-systeme")} }
            }
        }
    }
}

fn pick_syllabus() {
    crate::util::pick_one(".pdf,.txt,application/pdf,text/plain", |name, bytes| {
        crate::services::ensure(move || {
            let arr = js_sys::Uint8Array::from(bytes.as_slice());
            if let Ok(s) = crate::services::call_str("cal_syllabus", &[JsValue::from_str(&name), arr.into(), now()]) {
                apply_reply(&serde_json::from_str(&s).unwrap_or(Value::Null));
            }
            pump();
            core::refresh();
        });
    });
}

/// Calendrier : jour par jour, sources, événements, syllabus (modale).
#[component]
pub fn CalendarHost() -> Element {
    let _ = use_rev();
    if !OPEN.with(|o| o.get()) {
        return rsx! {};
    }
    let Some(v) = view() else { return rsx! {} };
    let mut ics = use_signal(String::new);
    let mut ev_name = use_signal(String::new);
    let mut ev_date = use_signal(String::new);
    let mut ev_time = use_signal(|| "09:00".to_string());
    let mut ev_weekly = use_signal(|| false);
    let signed = crate::net::account().is_some_and(|(_, t)| !t.is_empty());
    let app = format!("{}{}", crate::util::window().location().origin().unwrap_or_default(), crate::util::window().location().pathname().unwrap_or_default());
    let ret = format!("{app}?calendar=connected");
    let day = v.day.clone();
    let syl = v.syllabus.clone();
    rsx! {
        div { class: "scrim", onclick: move |_| close() }
        div { id: "cal-dialog", class: "modal wide cal-modal", role: "dialog", "aria-modal": "true", "aria-labelledby": "cal-title",
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { e.stop_propagation(); close(); } else { crate::a11y::trap(&e, "cal-dialog"); } },
            div { class: "pm-head",
                h2 { id: "cal-title", {crate::util::t("web-calendar-calendrier")} }
                div { class: "grow" }
                if v.syncing { span { class: "small dim", role: "status", {crate::util::t("web-calendar-synchronisation")} } }
                button { class: "btn small", disabled: !signed && v.ics.is_none(), onclick: move |_| { dispatch(json!({ "cmd": "sync_now" })); }, Icon { name: "refresh-cw" } span { {crate::util::t("web-calendar-synchroniser")} } }
                button { class: "icon-btn", "aria-label": crate::util::t("web-billing-fermer"), onclick: move |_| close(), Icon { name: "x" } }
            }
            div { class: "cal-body",
                section { class: "cal-day", "aria-label": crate::util::t("web-calendar-journee"),
                    div { class: "row",
                        button { class: "icon-btn small", "aria-label": crate::util::t("web-calendar-jour-precedent"), onclick: move |_| { dispatch(json!({ "cmd": "show_day", "offset": day.day_offset - 1 })); }, Icon { name: "chevron-left" } }
                        h3 { class: "grow center", "{day.label}" }
                        button { class: "icon-btn small", "aria-label": crate::util::t("web-calendar-jour-suivant"), onclick: move |_| { dispatch(json!({ "cmd": "show_day", "offset": day.day_offset + 1 })); }, Icon { name: "chevron-right" } }
                    }
                    if day.items.is_empty() {
                        p { class: "small dim", if day.no_more_today { {crate::util::t("web-calendar-plus-evenements-aujourd-hui")} } else { {crate::util::t("web-calendar-aucun-evenement-jour")} } }
                    }
                    ul { class: "cal-list",
                        for it in day.items.iter().cloned() { Item { key: "{it.occurrence.event_key}", item: it.clone() } }
                    }
                }
                section { class: "cal-side", "aria-label": crate::util::t("web-calendar-sources-evenements"),
                    h3 { {crate::util::t("web-calendar-sources")} }
                    if !signed { p { class: "small dim", {crate::util::t("web-calendar-connectez-vous-compte-encre")} } }
                    for c in v.connections.iter().cloned() {
                        div { key: "{c.connection_id}", class: "row small",
                            Icon { name: "calendar" }
                            span { class: "grow", "{c.provider} · {c.account_email}" if c.health != "healthy" { span { class: "danger-text", " ({c.health})" } } }
                            button { class: "btn small", onclick: { let id = c.connection_id.clone(); move |_| { dispatch(json!({ "cmd": "disconnect", "connection_id": id })); } }, {crate::util::t("web-calendar-deconnecter")} }
                        }
                    }
                    if v.connection["state"] == "connecting" { p { class: "small dim", role: "status", {crate::util::t("web-calendar-connexion")} } }
                    if v.connection["state"] == "error" { p { class: "small danger-text", if v.connection["reason"] == "scope_declined" { {crate::util::t("web-calendar-acces-agenda-refuse")} } else { {crate::util::t("web-calendar-connexion-impossible")} } } }
                    div { class: "row",
                        button { class: "btn small", disabled: !signed, onclick: { let r = ret.clone(); move |_| { dispatch(json!({ "cmd": "connect", "provider": "google", "return_to": r })); } }, {crate::util::t("web-calendar-google-agenda")} }
                        button { class: "btn small", disabled: !signed, onclick: { let r = ret.clone(); move |_| { dispatch(json!({ "cmd": "connect", "provider": "microsoft", "return_to": r })); } }, {crate::util::t("web-calendar-outlook")} }
                    }
                    if let Some(l) = v.ics.clone() {
                        div { class: "row small", Icon { name: "link" } span { class: "grow", "{l.host}" } button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "disconnect_ics" })); }, {crate::util::t("web-calendar-retirer")} } }
                    } else {
                        form { class: "row", onsubmit: move |e: FormEvent| { e.prevent_default(); dispatch(json!({ "cmd": "connect_ics", "url": ics().trim() })); ics.set(String::new()); },
                            input { class: "grow", r#type: "url", placeholder: "Lien ICS (https://… ou webcal://…)", "aria-label": crate::util::t("web-calendar-lien-calendrier-ics"), value: "{ics}", oninput: move |e: FormEvent| ics.set(e.value()) }
                            button { class: "btn small", r#type: "submit", disabled: ics().trim().is_empty(), {crate::util::t("web-calendar-ajouter")} }
                        }
                    }
                    h3 { {crate::util::t("web-calendar-ajouter-evenement")} }
                    form { class: "cal-form", onsubmit: move |e: FormEvent| {
                            e.prevent_default();
                            let date = ev_date();
                            let weekly = ev_weekly();
                            let weekday = js_sys::Date::new(&JsValue::from_str(&date)).get_day();
                            let days = if weekly { vec![(weekday + 6) % 7] } else { Vec::new() };
                            let form = serde_json::json!({ "cmd": "add_manual_event", "form": { "name": ev_name(), "repeats": weekly, "date": if date.is_empty() { serde_json::Value::Null } else { date.clone().into() }, "days": days, "time": format!("{}:00", ev_time()), "duration_min": 60 } });
                            dispatch(form);
                            ev_name.set(String::new());
                        },
                        input { r#type: "text", required: true, placeholder: crate::util::t("web-calendar-nom-cours-reunion"), "aria-label": crate::util::t("web-calendar-nom-evenement"), value: "{ev_name}", oninput: move |e: FormEvent| ev_name.set(e.value()) }
                        div { class: "row",
                            input { r#type: "date", required: true, "aria-label": crate::util::t("web-calendar-date"), value: "{ev_date}", oninput: move |e: FormEvent| ev_date.set(e.value()) }
                            input { r#type: "time", "aria-label": crate::util::t("web-calendar-heure"), value: "{ev_time}", oninput: move |e: FormEvent| ev_time.set(e.value()) }
                            label { class: "small", input { r#type: "checkbox", checked: ev_weekly(), onchange: move |e: FormEvent| ev_weekly.set(e.checked()) } {crate::util::t("web-calendar-chaque-semaine")} }
                            button { class: "btn small", r#type: "submit", {crate::util::t("web-calendar-ajouter")} }
                        }
                    }
                    h3 { {crate::util::t("web-calendar-syllabus")} }
                    match syl.phase["phase"].as_str().unwrap_or("idle") {
                        "parsing" => rsx! { p { class: "small", role: "status", {crate::util::t("web-calendar-analyse-syllabus")} } },
                        "submitting" => rsx! { p { class: "small", role: "status", {crate::util::t("web-calendar-ajout-cours")} } },
                        "failed" => rsx! {
                            p { class: "small danger-text", {syl.failure.as_ref().and_then(|f| f["title_key"].as_str().or(f["kind"].as_str()).map(str::to_owned)).unwrap_or_else(|| {crate::util::t("web-calendar-echec-analyse-syllabus")}.into())} }
                            div { class: "row",
                                button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "syllabus_retry" })); }, {crate::util::t("web-calendar-reessayer")} }
                                button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "syllabus_close" })); }, {crate::util::t("web-billing-fermer")} }
                            }
                        },
                        "review" => rsx! { SyllabusReview { review: syl.review.clone() } },
                        _ => rsx! {
                            p { class: "small dim", {crate::util::t("web-calendar-importez-syllabus-cours-pdf")} }
                            button { class: "btn small", disabled: !signed, onclick: move |_| pick_syllabus(), Icon { name: "file-up" } span { {crate::util::t("web-calendar-importer-syllabus")} } }
                        },
                    }
                    if !v.courses.is_empty() {
                        h3 { {crate::util::t("web-calendar-cours-2")} }
                        ul { class: "small",
                            for c in v.courses.iter().cloned() {
                                li { key: "{c.course.id}", class: "row",
                                    span { class: "grow", "{c.course.name}" if !c.sessions.is_empty() { span { class: "dim", " · {c.sessions.join(\", \")}" } } }
                                    button { class: "btn small", title: crate::util::t("web-calendar-exporter-seances-ics"), onclick: { let id = c.course.id.clone(); let name = c.course.name.clone(); move |_| {
                                        if let Ok(s) = crate::services::call("cal_export_ics", &[JsValue::from_str(&id)]) { if let Some(s) = s.as_string() { crate::util::download(s.as_bytes(), &format!("{name}.ics"), "text/calendar"); } }
                                    } }, "ICS" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SyllabusReview(review: Option<Review>) -> Element {
    let Some(r) = review else { return rsx! {} };
    rsx! {
        div { class: "syl-review",
            input { r#type: "text", "aria-label": crate::util::t("web-calendar-nom-cours"), value: "{r.course_name}", onchange: move |e: FormEvent| { dispatch(json!({ "cmd": "syllabus_set_course_name", "name": e.value() })); } }
            if let Some(m) = r.meeting_time_line.clone() { p { class: "small dim", "{m}" } }
            ul { class: "small",
                for (i, c) in r.classes.iter().enumerate() {
                    li { key: "c{i}", "{c.title} · {c.start}–{c.end}"
                        button { class: "icon-btn tiny", "aria-label": crate::util::t("web-calendar-retirer"), onclick: move |_| { dispatch(json!({ "cmd": "syllabus_remove_class", "index": i })); }, Icon { name: "x" } } }
                }
                for (i, d) in r.dates.iter().enumerate() {
                    li { key: "d{i}",
                        label { input { r#type: "checkbox", checked: d.include, onchange: move |_| { dispatch(json!({ "cmd": "syllabus_toggle_date", "index": i })); } } " {d.date} · {d.title}" }
                    }
                }
            }
            div { class: "row",
                button { class: "btn small primary", onclick: move |_| { dispatch(json!({ "cmd": "syllabus_submit" })); }, {crate::util::t("web-calendar-ajouter-cours")} }
                button { class: "btn small", onclick: move |_| { dispatch(json!({ "cmd": "syllabus_close" })); }, {crate::util::t("web-calendar-annuler")} }
            }
        }
    }
}

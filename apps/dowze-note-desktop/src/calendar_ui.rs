//! Calendrier dans la coquille (écrans 49, 50, 46 §4.4) : bloc « À venir » de la bibliothèque,
//! connexion (Google, Microsoft, lien ICS), « Mettre à jour les événements », cours et examens,
//! import de syllabus avec relecture, carte de rappel dans une petite fenêtre toujours au premier
//! plan (et en notification système), réunions du jour dans le menu de l'icône.
//!
//! Module enfant de `window.rs`. La logique est dans `nb-app` (`calendar::CalendarController`,
//! sans E/S) ; ce module exécute ses requêtes HTTP sur des fils (ureq : serveur Dowze Note avec le jeton
//! de la synchronisation, ou URL absolue d'un flux ICS lu par le client), rend les réponses par
//! `HttpResponse`, relaie les gestes et pousse la vue dans le global `Cal` de chaque fenêtre.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc;

use super::*;
use nb_app::calendar::nb_calendar::agenda::{ManualEventForm, PrimaryAction, Timing};
use nb_app::calendar::nb_calendar::reminder::{CardNote, MuteReason};
use nb_app::calendar::nb_calendar::syllabus::{Banner, ClassItem, DateItem, ImportSource, Phase};
use nb_app::calendar::nb_calendar::{self as nc, EventKind, Occurrence};
use nb_app::calendar::{CalendarCommand as C, CalendarController, CalendarNotice, CalendarReply, CalendarRequest, CalendarView, ConnectionState, HomeState};

/// Réponse d'une requête : (identifiant, statut — 0 = échec réseau —, corps, type).
type NetResult = (u64, u16, Vec<u8>, Option<String>);

/// Relecture complète au plus toutes les 10 minutes (le serveur prévient aussi par `notify`).
const REFRESH_EVERY_MS: i64 = 10 * 60_000;
/// Flux ICS lus par le client : 20 s, 5 redirections, 5 Mo.
const EXTERNAL_TIMEOUT_S: u64 = 20;
const EXTERNAL_LIMIT: u64 = 5 * 1024 * 1024;

struct CalState {
    ctrl: CalendarController,
    tx: mpsc::Sender<NetResult>,
    rx: mpsc::Receiver<NetResult>,
    inflight: usize,
    /// Serveur Dowze Note (réglage de la synchronisation) et jeton.
    base: String,
    token: String,
    /// Interrupteurs modifiés dans « Mettre à jour les événements » (pas encore enregistrés).
    selection: BTreeMap<String, bool>,
    /// Cartes de rappel déjà envoyées en notification.
    notified: BTreeSet<String>,
    /// Fenêtre de la carte de rappel affichée (clé de l'événement).
    reminder: Option<(String, crate::ReminderWindow)>,
    last_rev: u64,
    last_minute: i64,
    last_refresh: i64,
    last_config_check: i64,
    /// Dernier syllabus choisi (« Importer le document comme note »).
    syllabus_file: Option<(String, Vec<u8>)>,
    /// Captures : pas de réseau, pas de notification ; les requêtes attendent ici une réponse
    /// fournie par le script.
    offline: bool,
    parked: Vec<CalendarRequest>,
}

thread_local! {
    static CAL: RefCell<Option<CalState>> = const { RefCell::new(None) };
    static LAST_TICK: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

fn text_setting(store: &Store, key: &str) -> String {
    LibraryStore::setting(store, key).ok().flatten().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default().trim().to_string()
}

fn t(key: &str) -> String {
    nb_app::i18n::t(key)
}

/// Crée le contrôleur au premier usage (fuseau de l'appareil, serveur de la synchronisation).
fn ensure(win: &mut Win) {
    if CAL.with(|c| c.borrow().is_some()) {
        return;
    }
    let now = nb_app::now_ms();
    let mut ctrl = CalendarController::load(&win.lib.store);
    ctrl.dispatch(&mut win.lib, C::SetTimezone { name: crate::platform::local_tz_name() }, now);
    let base = text_setting(&win.lib.store, nb_app::sync::URL_KEY);
    let token = text_setting(&win.lib.store, nb_app::sync::TOKEN_KEY);
    let offline = crate::shots::active();
    ctrl.dispatch(&mut win.lib, C::SetServerEnabled { enabled: !base.is_empty() && !offline }, now);
    ctrl.dispatch(&mut win.lib, C::Refresh, now);
    let (tx, rx) = mpsc::channel();
    let st = CalState {
        ctrl,
        tx,
        rx,
        inflight: 0,
        base,
        token,
        selection: BTreeMap::new(),
        notified: BTreeSet::new(),
        reminder: None,
        last_rev: u64::MAX,
        last_minute: 0,
        last_refresh: now,
        last_config_check: now,
        syllabus_file: None,
        offline,
        parked: Vec::new(),
    };
    CAL.with(|c| *c.borrow_mut() = Some(st));
    flush_requests();
}

fn with_state<R>(f: impl FnOnce(&mut CalState) -> R) -> Option<R> {
    CAL.with(|c| c.borrow_mut().as_mut().map(f))
}

/// Exécute une commande du calendrier, ses requêtes, puis applique la réponse.
fn run(w: &Rc<RefCell<Win>>, cmd: C) -> CalendarReply {
    let now = nb_app::now_ms();
    let reply = {
        let mut win = w.borrow_mut();
        ensure(&mut win);
        let lib = &mut win.lib;
        with_state(|s| s.ctrl.dispatch(lib, cmd, now)).unwrap_or(CalendarReply::Ok)
    };
    flush_requests();
    notices(w);
    apply_reply(w, &reply);
    push_all();
    reply
}

// ------------------------------------------------------------------ requêtes HTTP

/// Lance les requêtes en attente, chacune sur un fil.
fn flush_requests() {
    let jobs = with_state(|s| {
        let reqs = s.ctrl.take_requests();
        if s.offline {
            s.parked.extend(reqs);
            return Vec::new();
        }
        s.inflight += reqs.len();
        reqs.into_iter().map(|r| (r, s.base.clone(), s.token.clone(), s.tx.clone())).collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for (req, base, token, tx) in jobs {
        std::thread::Builder::new()
            .name("dowze-note-calendrier".into())
            .spawn(move || {
                let r = execute(&base, &token, &req);
                let _ = tx.send(r);
                // Réveil de la boucle : la réponse est traitée au prochain tour.
                let _ = slint::invoke_from_event_loop(|| {});
            })
            .ok();
    }
}

/// Exécute une requête du contrôleur (bloquant ; sur un fil).
pub(super) fn execute(base: &str, token: &str, req: &CalendarRequest) -> NetResult {
    let url = if req.external { req.http.path.clone() } else { format!("{}{}", base.trim_end_matches('/'), req.http.path) };
    let mut cfg = ureq::Agent::config_builder().http_status_as_error(false).timeout_global(Some(std::time::Duration::from_secs(if req.external { EXTERNAL_TIMEOUT_S } else { 30 })));
    if req.external {
        cfg = cfg.max_redirects(5);
    }
    let agent: ureq::Agent = cfg.build().into();
    let method = req.http.method.to_uppercase();
    let auth = (!req.external && !token.is_empty()).then(|| format!("Bearer {token}"));
    let ctype = req.http.content_type.clone().unwrap_or_else(|| "application/json".into());
    macro_rules! with_auth {
        ($b:expr) => {{
            let b = $b.header("Accept", "application/json, text/calendar, */*");
            match &auth {
                Some(a) => b.header("Authorization", a.as_str()),
                None => b,
            }
        }};
    }
    let resp = match (method.as_str(), &req.http.body) {
        ("GET", _) => with_auth!(agent.get(&url)).call(),
        ("DELETE", None) => with_auth!(agent.delete(&url)).call(),
        ("DELETE", Some(b)) => with_auth!(agent.delete(&url)).force_send_body().header("Content-Type", ctype.as_str()).send(&b[..]),
        ("POST", b) => with_auth!(agent.post(&url)).header("Content-Type", ctype.as_str()).send(b.as_deref().unwrap_or(&[])),
        ("PUT", b) => with_auth!(agent.put(&url)).header("Content-Type", ctype.as_str()).send(b.as_deref().unwrap_or(&[])),
        ("PATCH", b) => with_auth!(agent.patch(&url)).header("Content-Type", ctype.as_str()).send(b.as_deref().unwrap_or(&[])),
        _ => return (req.id, 0, Vec::new(), None),
    };
    match resp {
        Ok(mut r) => {
            let status = r.status().as_u16();
            let ct = r.headers().get("content-type").and_then(|v| v.to_str().ok()).map(str::to_string);
            let limit = if req.external { EXTERNAL_LIMIT } else { 20 * 1024 * 1024 };
            match r.body_mut().with_config().limit(limit).read_to_vec() {
                Ok(body) => (req.id, status, body, ct),
                // Trop gros ou coupé : échec réseau pour le contrôleur.
                Err(_) => (req.id, 0, Vec::new(), None),
            }
        }
        Err(_) => (req.id, 0, Vec::new(), None),
    }
}

// ------------------------------------------------------------------ tour d'horloge

/// Tour d'horloge (boucle des fenêtres) : réponses arrivées, carte de rappel, relecture
/// périodique, réglages du serveur changés, vue rafraîchie à chaque minute.
pub(super) fn tick(w: &Rc<RefCell<Win>>) {
    let now_f = mono_ms();
    if now_f - LAST_TICK.with(|c| c.get()) < 200.0 {
        return;
    }
    LAST_TICK.with(|c| c.set(now_f));
    {
        let mut win = w.borrow_mut();
        ensure(&mut win);
    }
    let now = nb_app::now_ms();
    // Réponses.
    let arrived: Vec<NetResult> = with_state(|s| {
        let v: Vec<NetResult> = s.rx.try_iter().collect();
        s.inflight = s.inflight.saturating_sub(v.len());
        v
    })
    .unwrap_or_default();
    let mut changed = !arrived.is_empty();
    for (id, status, body, content_type) in arrived {
        let mut win = w.borrow_mut();
        let lib = &mut win.lib;
        with_state(|s| s.ctrl.dispatch(lib, C::HttpResponse { id, status, body, content_type }, now));
    }
    // Réglages du serveur (toutes les 5 s) et relecture périodique.
    let reconfigure = with_state(|s| now - s.last_config_check > 5_000).unwrap_or(false);
    if reconfigure {
        let (base, token) = {
            let win = w.borrow();
            (text_setting(&win.lib.store, nb_app::sync::URL_KEY), text_setting(&win.lib.store, nb_app::sync::TOKEN_KEY))
        };
        let moved = with_state(|s| {
            s.last_config_check = now;
            let moved = s.base != base || s.token != token;
            s.base = base.clone();
            s.token = token.clone();
            moved && !s.offline
        })
        .unwrap_or(false);
        if moved {
            let mut win = w.borrow_mut();
            let lib = &mut win.lib;
            with_state(|s| {
                s.ctrl.dispatch(lib, C::SetServerEnabled { enabled: !base.is_empty() }, now);
                s.ctrl.dispatch(lib, C::Refresh, now);
                s.last_refresh = now;
            });
            changed = true;
        }
    }
    let due_refresh = with_state(|s| !s.offline && !s.base.is_empty() && now - s.last_refresh > REFRESH_EVERY_MS).unwrap_or(false);
    if due_refresh {
        let mut win = w.borrow_mut();
        let lib = &mut win.lib;
        with_state(|s| {
            s.ctrl.dispatch(lib, C::Refresh, now);
            s.last_refresh = now;
        });
    }
    // Carte de rappel : à l'échéance annoncée par la vue.
    let wake = with_state(|s| s.ctrl.next_wake_ms().is_some_and(|t| t <= now)).unwrap_or(false);
    if wake {
        let mut win = w.borrow_mut();
        let lib = &mut win.lib;
        with_state(|s| s.ctrl.dispatch(lib, C::ReminderTick, now));
        changed = true;
    }
    flush_requests();
    notices(w);
    let minute = now / 60_000;
    let stale = with_state(|s| s.ctrl.revision != s.last_rev || s.last_minute != minute).unwrap_or(false);
    if changed || stale {
        push_all();
    }
}

/// Message `notify` du serveur (WebSocket) : `calendar_changed` relit les événements.
#[allow(dead_code)] // nb-sync ne remonte pas encore les messages `notify` (relecture périodique en attendant).
pub(super) fn server_notify(w: &Rc<RefCell<Win>>, json: &str) {
    run(w, C::ServerNotify { json: json.to_string() });
}

// ------------------------------------------------------------------ réponses et avis

fn notices(w: &Rc<RefCell<Win>>) {
    let list = with_state(|s| s.ctrl.take_notices()).unwrap_or_default();
    for n in list {
        let msg = match n {
            CalendarNotice::SyncComplete => Some(t("calendar-sync-complete")),
            CalendarNotice::SyncFailed => Some(t("calendar-sync-failed")),
            CalendarNotice::DisconnectFailed => Some(t("calendar-disconnect-failed")),
            CalendarNotice::ConnectFailed => Some(t("calendar-connect-failed")),
            CalendarNotice::MicrosoftRevokeHint => Some(t("calendar-microsoft-revoke-hint")),
            CalendarNotice::IcsConnected { host } => {
                set_all(|a| a.global::<crate::Cal>().set_ics_error("".into()));
                Some(nb_app::i18n::t_args("calendar-link-connected-to", &[("host", host.as_str().into())]))
            }
            CalendarNotice::IcsError { error } => {
                let key = match error {
                    nc::ics::IcsError::InvalidUrl => "calendar-link-invalid",
                    nc::ics::IcsError::NotACalendar => "calendar-link-not-calendar",
                    nc::ics::IcsError::TooLarge => "calendar-link-too-large",
                    nc::ics::IcsError::FetchFailed { .. } => "calendar-link-failed",
                };
                let text = t(key);
                set_all(|a| a.global::<crate::Cal>().set_ics_error(text.as_str().into()));
                None
            }
        };
        if let Some(m) = msg {
            w.borrow_mut().toast(&m);
        }
    }
}

fn set_all(f: impl Fn(&AppWindow)) {
    for win in WINDOWS.with(|ws| ws.borrow().clone()) {
        if let Some(a) = win.borrow().app() {
            f(&a);
        }
    }
}

fn apply_reply(w: &Rc<RefCell<Win>>, r: &CalendarReply) {
    match r {
        CalendarReply::OpenUrl { url } => {
            if let Err(e) = crate::platform::open_url(url) {
                w.borrow_mut().toast(&e);
            }
        }
        CalendarReply::Note { note_id, .. } => {
            close_modal_all();
            w.borrow_mut().open_note(note_id, 0);
        }
        CalendarReply::Record { note_id, intent } => {
            close_modal_all();
            w.borrow_mut().open_note(note_id, 0);
            if intent.start_recording && !audio_ui::is_recording() {
                // Réunion : micro et son de l'ordinateur (repli sur le micro sans autorisation).
                audio_ui::run(w, nb_app::audio::AudioCommand::SetSources { sources: 2 });
                audio_ui::toggle_record(w);
            }
            if let Some(u) = &intent.open_url {
                let _ = crate::platform::open_url(u);
            }
        }
        CalendarReply::Join { url: Some(u) } => {
            let _ = crate::platform::open_url(u);
        }
        CalendarReply::Error { message } => w.borrow_mut().toast(message),
        _ => {}
    }
}

fn close_modal_all() {
    set_all(|a| a.global::<crate::Cal>().set_modal("".into()));
}

// ------------------------------------------------------------------ vue

fn local_hm(ms: i64, tz: nc::Tz) -> String {
    let secs = ms.div_euclid(1000) + i64::from(nc::time::offset_secs(ms, tz));
    chrono::DateTime::from_timestamp(secs, 0).map(|d| d.naive_utc().format("%H:%M").to_string()).unwrap_or_default()
}

fn local_date_label(ms: i64, tz: nc::Tz) -> String {
    nc::time::short_date(nc::time::local_date(ms, tz))
}

fn kind_label(k: EventKind) -> String {
    match k {
        EventKind::Course => tr("desktop-calendar-kind-course"),
        EventKind::Exam => tr("desktop-calendar-examen"),
        EventKind::Deadline => tr("desktop-calendar-kind-deadline"),
        EventKind::Meeting => tr("calendar-meeting"),
        EventKind::Other => tr("calendar-event"),
    }
}

fn kind_color(k: EventKind) -> slint::Color {
    match k {
        EventKind::Course => slint::Color::from_rgb_u8(0x1d, 0x85, 0x82),
        EventKind::Exam => slint::Color::from_rgb_u8(0xd9, 0x48, 0x3b),
        EventKind::Deadline => slint::Color::from_rgb_u8(0xe0, 0x9a, 0x1f),
        EventKind::Meeting => slint::Color::from_rgb_u8(0x3f, 0x6f, 0xd8),
        EventKind::Other => slint::Color::from_rgb_u8(0x8a, 0x8f, 0x98),
    }
}

fn rgba(c: u32) -> slint::Color {
    slint::Color::from_argb_u8((c & 0xff) as u8, (c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8)
}

fn time_range(o: &Occurrence, tz: nc::Tz) -> String {
    if o.all_day {
        tr("ios-calendar-toute-journee")
    } else {
        format!("{} – {}", local_hm(o.start_ms, tz), local_hm(o.end_ms, tz))
    }
}

fn item_record(v: &CalendarView, it: &nc::agenda::UpcomingItem, tz: nc::Tz) -> crate::CalItem {
    let o = &it.occurrence;
    let color = o.course_id.as_ref().and_then(|c| v.courses.iter().find(|r| &r.course.id == c)).map(|r| rgba(r.course.color)).unwrap_or_else(|| kind_color(o.kind));
    let mut sub = vec![kind_label(o.kind).to_string()];
    if let Some(l) = o.location.as_ref().filter(|l| !l.is_empty()) {
        sub.push(l.clone());
    }
    if o.attendees_count > 1 {
        sub.push(format!("{} participants", o.attendees_count));
    }
    crate::CalItem {
        key: o.event_key.as_str().into(),
        series: nc::agenda::CalendarState::group_key(o).into(),
        title: (if o.title.is_empty() { "(Sans titre)" } else { o.title.as_str() }).into(),
        time: time_range(o, tz).into(),
        sub: sub.join(" · ").into(),
        timing: match it.timing {
            Timing::HappeningNow => 0,
            Timing::StartingSoon => 1,
            Timing::Later => 2,
            Timing::Ended => 3,
        },
        action: match it.action {
            PrimaryAction::OpenNote { .. } => 0,
            PrimaryAction::Record => 1,
            PrimaryAction::StartNote => 2,
        },
        can_join: it.can_join,
        notify: it.notify,
        color,
    }
}

fn home_index(h: HomeState) -> i32 {
    match h {
        HomeState::NotConnected => 0,
        HomeState::NoCalendar => 1,
        HomeState::Loading => 2,
        HomeState::NoEvents => 3,
        HomeState::NoAccess => 4,
        HomeState::Reconnect => 5,
        HomeState::LoadFailed => 6,
        HomeState::Ready => 7,
    }
}

fn home_text(h: HomeState) -> String {
    t(match h {
        HomeState::NotConnected => "calendar-state-not-connected",
        HomeState::NoCalendar => "calendar-state-no-calendar",
        HomeState::Loading => "calendar-state-loading",
        HomeState::NoEvents => "calendar-state-no-events",
        HomeState::NoAccess => "calendar-state-no-access",
        HomeState::Reconnect => "calendar-state-reconnect",
        HomeState::LoadFailed => "calendar-state-load-failed",
        HomeState::Ready => "calendar-coming-up",
    })
}

fn provider_label(p: &str) -> &str {
    match p {
        "google" => "Google",
        "microsoft" => "Microsoft",
        other => other,
    }
}

fn section_of(k: EventKind) -> (u8, String) {
    match k {
        EventKind::Course => (0, tr("desktop-calendar-cours")),
        EventKind::Exam | EventKind::Deadline => (1, tr("desktop-calendar-examens-echeances")),
        _ => (2, tr("desktop-calendar-autres")),
    }
}

fn source_label(s: nc::SourceKind) -> &'static str {
    match s {
        nc::SourceKind::Google => "Google",
        nc::SourceKind::Microsoft => "Microsoft",
        nc::SourceKind::Ics => "ICS",
        nc::SourceKind::Manual => "Dowze Note",
        nc::SourceKind::Syllabus => "Syllabus",
        nc::SourceKind::Other => "Serveur",
    }
}

/// Pousse la vue dans toutes les fenêtres, la carte de rappel et l'icône.
pub(super) fn push_all() {
    let now = nb_app::now_ms();
    let Some((v, tz, selection)) = with_state(|s| {
        let v = s.ctrl.view(now);
        s.last_rev = s.ctrl.revision;
        s.last_minute = now / 60_000;
        (v, s.ctrl.tz, s.selection.clone())
    }) else {
        return;
    };
    let items: Vec<crate::CalItem> = v.day.items.iter().map(|it| item_record(&v, it, tz)).collect();
    let mut groups: Vec<_> = v.groups.iter().collect();
    groups.sort_by_key(|g| (section_of(g.kind).0, g.next_start_ms));
    let mut last_section = 255u8;
    let groups: Vec<crate::CalGroup> = groups
        .iter()
        .map(|g| {
            let (sec, label) = section_of(g.kind);
            let first = sec != last_section;
            last_section = sec;
            let when = g.recurrence.clone().unwrap_or_else(|| format!("{} {}", local_date_label(g.next_start_ms, tz), local_hm(g.next_start_ms, tz)));
            let notify = v.upcoming.iter().find(|u| nc::agenda::CalendarState::group_key(&u.occurrence) == g.group_key).map(|u| u.notify).unwrap_or(true);
            crate::CalGroup {
                key: g.group_key.as_str().into(),
                section: label.into(),
                first_of_section: first,
                title: (if g.title.is_empty() { "(Sans titre)" } else { g.title.as_str() }).into(),
                info: format!("{when} · {}", source_label(g.source)).into(),
                selected: selection.get(&g.group_key).copied().unwrap_or(g.selected),
                notify,
                added_by_you: g.added_by_you,
            }
        })
        .collect();
    let courses: Vec<crate::CalCourse> = v
        .courses
        .iter()
        .map(|r| crate::CalCourse {
            id: r.course.id.as_str().into(),
            name: r.course.name.as_str().into(),
            color: rgba(r.course.color),
            sessions: r.sessions.join("\n").into(),
            exams: ModelRc::new(VecModel::from(
                r.exams
                    .iter()
                    .map(|e| crate::CalExam {
                        uid: e.uid.as_str().into(),
                        title: format!("{} · {}", e.title, kind_label(e.kind)).into(),
                        when: if e.all_day { local_date_label(e.start_ms, tz) } else { format!("{} {}", local_date_label(e.start_ms, tz), local_hm(e.start_ms, tz)) }.into(),
                    })
                    .collect::<Vec<_>>(),
            )),
            has_folder: r.folder_id.is_some(),
        })
        .collect();
    let conns: Vec<crate::CalConn> = v
        .connections
        .iter()
        .map(|c| crate::CalConn {
            id: c.connection_id.as_str().into(),
            label: format!("{} · {}{}", provider_label(&c.provider), c.account_email, if c.health == "healthy" { String::new() } else { format!(" ({})", c.health) }).into(),
            health: c.health.as_str().into(),
        })
        .collect();
    let status = match (&v.connection, v.connections.first(), &v.ics) {
        (ConnectionState::Connecting { .. }, _, _) => t("calendar-connecting"),
        (_, Some(c), _) if c.health != "revoked" => format!("{} · {}", provider_label(&c.provider), c.account_email),
        (_, _, Some(ics)) => format!("ICS · {}", ics.host),
        _ if v.syncing => tr("web-calendar-synchronisation"),
        _ => String::new(),
    };
    let server_on = with_state(|s| !s.base.is_empty() && !s.offline).unwrap_or(false);
    // Syllabus.
    let sy = &v.syllabus;
    let phase = match &sy.phase {
        Phase::Idle => 0,
        Phase::Parsing { .. } => 1,
        Phase::Review => 2,
        Phase::Failed { .. } => 3,
        Phase::Submitting => 4,
    };
    let (fail_title, fail_body, primary) = sy
        .failure
        .as_ref()
        .map(|f| (f.title_key.map(t).unwrap_or_else(|| tr("ios-app-import-impossible")), t(f.body_key), f.primary.to_string()))
        .unwrap_or_default();
    let banner = sy
        .banner
        .map(|b| {
            t(match b {
                Banner::Review => "syllabus-banner-review",
                Banner::AllPast => "syllabus-banner-all-past",
                Banner::NoDates => "syllabus-banner-no-dates",
            })
        })
        .unwrap_or_default();
    let (course, meeting, classes, dates) = match &sy.review {
        Some(r) => (
            r.course_name.clone(),
            r.meeting_time_line.clone().unwrap_or_default(),
            r.classes
                .iter()
                .map(|c| crate::SylClass { title: c.title.as_str().into(), schedule: c.schedule_label().into(), location: c.location.clone().unwrap_or_default().into(), past: c.past })
                .collect::<Vec<_>>(),
            r.dates
                .iter()
                .map(|d| crate::SylDate { title: d.title.as_str().into(), kind: kind_label(d.kind).into(), date: d.date_label().into(), include: d.include, past: d.past })
                .collect::<Vec<_>>(),
        ),
        None => Default::default(),
    };
    let reminder = v.reminder.clone();
    for win in WINDOWS.with(|ws| ws.borrow().clone()) {
        let w = win.borrow();
        let Some(a) = w.app() else { continue };
        let c = a.global::<crate::Cal>();
        c.set_enabled(true);
        c.set_show_home(w.lib.collection == Collection::All && w.lib.query.as_deref().unwrap_or("").is_empty() && !w.lib.select_mode);
        c.set_home(home_index(v.home));
        c.set_home_text(home_text(v.home).into());
        c.set_day_label(v.day.label.as_str().into());
        c.set_day_offset(v.day.day_offset as i32);
        c.set_items(ModelRc::new(VecModel::from(items.clone())));
        c.set_no_more_today(v.day.no_more_today);
        c.set_status(status.as_str().into());
        c.set_server_on(server_on);
        c.set_syncing(v.syncing);
        c.set_connecting(matches!(v.connection, ConnectionState::Connecting { .. }));
        c.set_connections(ModelRc::new(VecModel::from(conns.clone())));
        c.set_ics_host(v.ics.as_ref().map(|i| i.host.clone()).unwrap_or_default().into());
        c.set_groups(ModelRc::new(VecModel::from(groups.clone())));
        c.set_courses(ModelRc::new(VecModel::from(courses.clone())));
        c.set_syl_phase(phase);
        c.set_syl_file(sy.file_name.clone().unwrap_or_default().into());
        c.set_syl_course(course.as_str().into());
        c.set_syl_meeting(meeting.as_str().into());
        c.set_syl_banner(banner.as_str().into());
        if let Some(col) = sy.course_color {
            c.set_syl_color(rgba(col));
        }
        c.set_syl_classes(ModelRc::new(VecModel::from(classes.clone())));
        c.set_syl_dates(ModelRc::new(VecModel::from(dates.clone())));
        c.set_syl_fail_title(fail_title.as_str().into());
        c.set_syl_fail_body(fail_body.as_str().into());
        c.set_syl_primary(primary.as_str().into());
        c.set_syl_submit_failed(sy.submit_failed);
        // Import terminé : la relecture se ferme.
        if phase == 0 && c.get_modal() == "syllabus" {
            c.set_modal("".into());
        }
    }
    // Réunions du jour pour l'icône (non terminées).
    let today = nc::time::local_date(now, tz);
    let meetings: Vec<dowze_note_sys::tray::Meeting> = v
        .upcoming
        .iter()
        .filter(|u| u.timing != Timing::Ended && !u.occurrence.all_day && nc::time::local_date(u.occurrence.start_ms, tz) == today)
        .take(6)
        .map(|u| dowze_note_sys::tray::Meeting {
            id: u.occurrence.event_key.clone(),
            title: u.occurrence.title.clone(),
            start_unix: u.occurrence.start_ms / 1000,
            end_unix: u.occurrence.end_ms / 1000,
            time_range: time_range(&u.occurrence, tz),
        })
        .collect();
    sys_ui::set_meetings(meetings);
    show_reminder(reminder, tz);
}

// ------------------------------------------------------------------ carte de rappel

fn show_reminder(card: Option<nc::reminder::ReminderCard>, tz: nc::Tz) {
    let current = with_state(|s| s.reminder.as_ref().map(|r| r.0.clone())).flatten();
    match card {
        None => {
            if let Some((_, win)) = with_state(|s| s.reminder.take()).flatten() {
                let _ = win.hide();
            }
        }
        Some(c) if current.as_deref() == Some(c.event_key.as_str()) => {
            if let Some(Some(rw)) = with_state(|s| s.reminder.as_ref().map(|r| r.1.as_weak())) {
                if let Some(rw) = rw.upgrade() {
                    rw.set_when(reminder_when(&c, tz).into());
                }
            }
        }
        Some(c) => {
            if let Some((_, old)) = with_state(|s| s.reminder.take()).flatten() {
                let _ = old.hide();
            }
            let title = if c.event_title.is_empty() { t("calendar-reminder-title-untitled") } else { nb_app::i18n::t_args("calendar-reminder-title", &[("title", c.event_title.as_str().into())]) };
            let Ok(rw) = crate::ReminderWindow::new() else { return };
            crate::window::install_tr(&rw.global::<crate::Tr>());
            rw.set_card_title(title.as_str().into());
            rw.set_when(reminder_when(&c, tz).into());
            rw.set_consent(if c.needs_consent_modal { t("calendar-recording-consent") } else { String::new() }.into());
            rw.set_can_join(c.join_url.is_some());
            rw.set_note_exists(matches!(c.note, CardNote::Open { .. }));
            rw.on_record(|| card_action(C::ReminderRecord));
            rw.on_join(|| card_action(C::ReminderJoin));
            rw.on_dismiss(|| card_action(C::ReminderDismiss));
            rw.on_mute(|i| card_action(C::ReminderMute { reason: if i == 0 { MuteReason::CantRecord } else { MuteReason::NoNotesNeeded } }));
            let _ = rw.show();
            place_top_right(&rw);
            let offline = with_state(|s| s.offline).unwrap_or(true);
            let first = with_state(|s| s.notified.insert(c.event_key.clone())).unwrap_or(false);
            if first && !offline {
                sys_ui::notify_meeting(&c.event_key, &title, &t("calendar-reminder-subtitle"));
            }
            with_state(|s| s.reminder = Some((c.event_key.clone(), rw)));
        }
    }
}

fn reminder_when(c: &nc::reminder::ReminderCard, tz: nc::Tz) -> String {
    let range = format!("{} – {}", local_hm(c.start_ms, tz), local_hm(c.end_ms, tz));
    match c.minutes_until_start {
        m if m > 1 => tr2("desktop-calendar-min", range, m),
        1 => tr1("desktop-calendar-1-min", range),
        0 => tr1("desktop-calendar-commence-maintenant", range),
        _ => format!("{range} · {}", t("calendar-happening-now")),
    }
}

/// Coin haut-droit de l'écran (au-dessus des autres fenêtres).
fn place_top_right(rw: &crate::ReminderWindow) {
    use slint::winit_030::WinitWindowAccessor;
    rw.window().with_winit_window(|ww| {
        if let Some(m) = ww.current_monitor().or_else(|| ww.primary_monitor()) {
            let size = m.size();
            let pos = m.position();
            let outer = ww.outer_size();
            let x = pos.x + size.width as i32 - outer.width as i32 - (24.0 * m.scale_factor()) as i32;
            let y = pos.y + (48.0 * m.scale_factor()) as i32;
            ww.set_outer_position(slint::winit_030::winit::dpi::PhysicalPosition::new(x, y));
        }
    });
}

fn card_action(cmd: C) {
    let Some(w) = phase2::active_window().or_else(|| WINDOWS.with(|ws| ws.borrow().first().cloned())) else { return };
    run(&w, cmd);
}

/// Réunion choisie dans le menu de l'icône ou dans une notification : note de l'événement, et
/// enregistrement si demandé. Vrai si l'événement est connu.
pub(super) fn meeting(w: &Rc<RefCell<Win>>, event_key: &str, record: bool) -> bool {
    {
        let mut win = w.borrow_mut();
        ensure(&mut win);
    }
    let card = with_state(|s| s.reminder.as_ref().map(|r| r.0.clone())).flatten();
    if record && card.as_deref() == Some(event_key) {
        run(w, C::ReminderRecord);
        return true;
    }
    match run(w, C::NewNoteForEvent { event_key: event_key.to_string() }) {
        CalendarReply::Note { .. } => {
            if record && !audio_ui::is_recording() {
                audio_ui::run(w, nb_app::audio::AudioCommand::SetSources { sources: 2 });
                audio_ui::toggle_record(w);
            }
            true
        }
        _ => false,
    }
}

/// Retour du navigateur après la connexion d'un calendrier (`dowze-note://calendar-connected…`).
pub(super) fn oauth_returned(w: &Rc<RefCell<Win>>, url: &str) {
    run(w, C::OAuthReturned { url: url.to_string() });
    if let Some(a) = w.borrow().app() {
        a.global::<crate::Cal>().set_modal("".into());
    }
}

// ------------------------------------------------------------------ formulaires

fn parse_days(s: &str) -> Vec<u32> {
    s.split(',').filter_map(|d| d.trim().parse::<u32>().ok()).filter(|d| *d < 7).collect()
}

fn set_form_error(w: &Rc<RefCell<Win>>, msg: &str) {
    if let Some(a) = w.borrow().app() {
        a.global::<crate::Cal>().set_form_error(msg.into());
    }
}

/// Ouvre un sous-formulaire (date ou séances) prérempli.
fn open_form(w: &Rc<RefCell<Win>>, modal: &str, target: &str, index: i32) {
    let review = with_state(|s| s.ctrl.view(nb_app::now_ms()).syllabus.review).flatten();
    let Some(a) = w.borrow().app() else { return };
    let c = a.global::<crate::Cal>();
    let mut days = [false; 7];
    let (mut title, mut date, mut time, mut end, mut location, mut kind) = (String::new(), String::new(), String::new(), String::new(), String::new(), 0);
    if target == "syl" && index >= 0 {
        if let Some(r) = &review {
            if modal == "class-form" {
                if let Some(cl) = r.classes.get(index as usize) {
                    title = cl.title.clone();
                    for d in &cl.weekdays {
                        days[(*d as usize) % 7] = true;
                    }
                    time = nc::time::hhmm(cl.start);
                    end = nc::time::hhmm(cl.end);
                    location = cl.location.clone().unwrap_or_default();
                }
            } else if let Some(d) = r.dates.get(index as usize) {
                title = d.title.clone();
                date = d.date.format("%Y-%m-%d").to_string();
                time = d.time.map(nc::time::hhmm).unwrap_or_default();
                kind = match d.kind {
                    EventKind::Exam => 0,
                    EventKind::Deadline => 1,
                    _ => 2,
                };
            }
        }
    }
    c.set_form_target(target.into());
    c.set_form_index(index);
    c.set_f_title(title.into());
    c.set_f_date(date.into());
    c.set_f_time(time.into());
    c.set_f_end(end.into());
    c.set_f_location(location.into());
    c.set_f_kind(kind);
    c.set_f_days(ModelRc::new(VecModel::from(days.to_vec())));
    c.set_form_error("".into());
    c.set_modal(modal.into());
}

fn pick_syllabus(w: &Rc<RefCell<Win>>) {
    let Some(path) = rfd::FileDialog::new().set_title(tr("desktop-calendar-importer-syllabus")).add_filter("Syllabus", &["pdf", "txt", "md"]).pick_file() else { return };
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("syllabus.pdf").to_string();
    match std::fs::read(&path) {
        Ok(bytes) => start_syllabus(w, &name, bytes),
        Err(e) => w.borrow_mut().toast(&e.to_string()),
    }
}

/// Lance l'analyse d'un syllabus (fichier choisi, ou captures).
pub(super) fn start_syllabus(w: &Rc<RefCell<Win>>, name: &str, bytes: Vec<u8>) {
    with_state(|s| s.syllabus_file = Some((name.to_string(), bytes.clone())));
    if let Some(a) = w.borrow().app() {
        a.global::<crate::Cal>().set_modal("syllabus".into());
    }
    run(w, C::SyllabusStart { source: ImportSource::HomeCard, file_name: name.to_string(), bytes });
}

fn import_anyway(w: &Rc<RefCell<Win>>) {
    let file = with_state(|s| s.syllabus_file.clone()).flatten();
    run(w, C::SyllabusClose);
    let Some((name, bytes)) = file else { return };
    let res = {
        let mut win = w.borrow_mut();
        let pdf = win.pdf.clone();
        pdf.import_as_note(&mut win.lib, bytes, &name)
    };
    match res {
        Ok(id) => {
            w.borrow_mut().push_library();
            w.borrow_mut().open_note(&id, 0);
        }
        Err(e) => w.borrow_mut().toast(&e),
    }
}

// ------------------------------------------------------------------ gestes

fn act(w: &Rc<RefCell<Win>>, verb: &str, arg: &str) {
    let day = || w.borrow().app().map(|a| a.global::<crate::Cal>().get_day_offset() as i64).unwrap_or(0);
    match verb {
        "prev" => {
            run(w, C::ShowDay { offset: day() - 1 });
        }
        "next" => {
            run(w, C::ShowDay { offset: day() + 1 });
        }
        "today" => {
            run(w, C::ShowDay { offset: 0 });
        }
        "sync" => {
            run(w, C::SyncNow);
        }
        "refresh" => {
            run(w, C::Refresh);
        }
        "connect" => {
            run(w, C::Connect { provider: arg.to_string(), return_to: Some("dowze-note://calendar-connected".into()) });
        }
        "disconnect" => {
            run(w, C::Disconnect { connection_id: arg.to_string() });
        }
        "disconnect-ics" => {
            run(w, C::DisconnectIcs);
        }
        "no-calendar" => {
            run(w, C::ChooseNoCalendar);
            close_modal_all();
        }
        "item" => {
            // Action principale : enregistrer une réunion (note créée au besoin), sinon la note.
            let action = with_state(|s| s.ctrl.view(nb_app::now_ms()).day.items.iter().find(|i| i.occurrence.event_key == arg).map(|i| i.action.clone())).flatten();
            match action {
                Some(PrimaryAction::Record) => {
                    meeting(w, arg, true);
                }
                Some(_) => {
                    run(w, C::NewNoteForEvent { event_key: arg.to_string() });
                }
                None => {}
            }
        }
        "join" => {
            let url = with_state(|s| s.ctrl.view(nb_app::now_ms()).day.items.iter().find(|i| i.occurrence.event_key == arg).and_then(|i| i.occurrence.join_url.clone())).flatten();
            if let Some(u) = url {
                let _ = crate::platform::open_url(&u);
            }
        }
        "notify" => {
            let on = with_state(|s| {
                let v = s.ctrl.view(nb_app::now_ms());
                v.upcoming.iter().chain(v.day.items.iter()).find(|u| nc::agenda::CalendarState::group_key(&u.occurrence) == arg).map(|u| u.notify).unwrap_or(true)
            })
            .unwrap_or(true);
            run(w, C::SetNotify { group_key: arg.to_string(), on: !on });
        }
        "toggle-group" => {
            let i: usize = arg.parse().unwrap_or(usize::MAX);
            let g = with_state(|s| s.ctrl.view(nb_app::now_ms()).groups).unwrap_or_default();
            let mut sorted: Vec<_> = g.iter().collect();
            sorted.sort_by_key(|g| (section_of(g.kind).0, g.next_start_ms));
            if let Some(g) = sorted.get(i) {
                let key = g.group_key.clone();
                let cur = with_state(|s| s.selection.get(&key).copied()).flatten().unwrap_or(g.selected);
                with_state(|s| s.selection.insert(key, !cur));
                push_all();
            }
        }
        "apply-groups" => {
            let sel: Vec<(String, bool)> = with_state(|s| std::mem::take(&mut s.selection).into_iter().collect()).unwrap_or_default();
            run(w, C::ApplySelection { selection: sel });
            close_modal_all();
        }
        "cancel-groups" => {
            with_state(|s| s.selection.clear());
            close_modal_all();
            push_all();
        }
        "remove-event" => {
            // Clé de groupe (« manual:uid », « syllabus:uid@… ») ou identifiant d'événement.
            let uid = arg.split_once(':').map(|(_, r)| r).unwrap_or(arg);
            let uid = uid.split('@').next().unwrap_or(uid);
            run(w, C::RemoveEvent { uid: uid.to_string() });
        }
        "remove-course" => {
            run(w, C::RemoveCourse { course_id: arg.to_string() });
        }
        "course-folder" => {
            if let CalendarReply::Created { id } = run(w, C::CourseFolder { course_id: arg.to_string() }) {
                let mut win = w.borrow_mut();
                win.lib.select_collection(Collection::Folder(id));
                win.push_library();
                close_modal_all();
            } else {
                let folder = with_state(|s| s.ctrl.view(nb_app::now_ms()).courses.iter().find(|c| c.course.id == arg).and_then(|c| c.folder_id.clone())).flatten();
                if let Some(id) = folder {
                    let mut win = w.borrow_mut();
                    win.lib.select_collection(Collection::Folder(id));
                    win.push_library();
                    close_modal_all();
                }
            }
        }
        "event-form" => {
            if let Some(a) = w.borrow().app() {
                let c = a.global::<crate::Cal>();
                c.set_f_date(nc::time::local_date(nb_app::now_ms(), with_state(|s| s.ctrl.tz).unwrap_or(nc::Tz::UTC)).format("%Y-%m-%d").to_string().into());
                c.set_f_time("10:00".into());
                c.set_f_days(ModelRc::new(VecModel::from(vec![false; 7])));
                c.set_form_error("".into());
                c.set_modal("event-form".into());
            }
        }
        "date-form" => open_form(w, "date-form", arg, -1),
        "class-form" => open_form(w, "class-form", arg, -1),
        "syl-edit-class" => open_form(w, "class-form", "syl", arg.parse().unwrap_or(-1)),
        "syl-edit-date" => open_form(w, "date-form", "syl", arg.parse().unwrap_or(-1)),
        "syl-pick" => pick_syllabus(w),
        "syl-retry" => {
            run(w, C::SyllabusRetry);
        }
        "syl-anyway" => import_anyway(w),
        "syl-toggle" => {
            run(w, C::SyllabusToggleDate { index: arg.parse().unwrap_or(usize::MAX) });
        }
        "syl-remove-class" => {
            run(w, C::SyllabusRemoveClass { index: arg.parse().unwrap_or(usize::MAX) });
        }
        "syl-remove-date" => {
            run(w, C::SyllabusRemoveDate { index: arg.parse().unwrap_or(usize::MAX) });
        }
        "syl-submit" => {
            if let CalendarReply::Created { .. } = run(w, C::SyllabusSubmit) {
                close_modal_all();
                w.borrow_mut().push_library();
                w.borrow_mut().toast(&tr("desktop-calendar-cours-ajoute-calendrier"));
            }
        }
        "syl-close" => {
            run(w, C::SyllabusClose);
            close_modal_all();
        }
        _ => {}
    }
}

fn save_date(w: &Rc<RefCell<Win>>, title: &str, kind: i32, date: &str, time: &str) {
    let Some(d) = nc::time::parse_ymd(date.trim()) else {
        set_form_error(w, &t("calendar-form-missing-date"));
        return;
    };
    let time = if time.trim().is_empty() { None } else { nc::time::parse_hhmm(time.trim()) };
    let kind = match kind {
        0 => EventKind::Exam,
        1 => EventKind::Deadline,
        _ => EventKind::Other,
    };
    let item = DateItem { title: title.trim().to_string(), kind, date: d, time, duration_min: None, include: true, past: false };
    let (target, index) = w.borrow().app().map(|a| (a.global::<crate::Cal>().get_form_target().to_string(), a.global::<crate::Cal>().get_form_index())).unwrap_or_default();
    let reply = if target == "syl" {
        run(w, C::SyllabusUpsertDate { index: (index >= 0).then_some(index as usize), date: item })
    } else {
        run(w, C::AddExam { course_id: target.clone(), date: item })
    };
    match reply {
        CalendarReply::Error { message } => set_form_error(w, &form_message(&message)),
        _ => {
            if let Some(a) = w.borrow().app() {
                a.global::<crate::Cal>().set_modal(if target == "syl" { "syllabus" } else { "courses" }.into());
            }
        }
    }
}

fn save_class(w: &Rc<RefCell<Win>>, title: &str, days: &str, start: &str, end: &str, location: &str) {
    let (Some(s), Some(e)) = (nc::time::parse_hhmm(start.trim()), nc::time::parse_hhmm(end.trim())) else {
        set_form_error(w, &t("syllabus-fill-required"));
        return;
    };
    let item = ClassItem {
        title: title.trim().to_string(),
        weekdays: parse_days(days),
        start: s,
        end: e,
        first_date: None,
        last_date: None,
        location: (!location.trim().is_empty()).then(|| location.trim().to_string()),
        past: false,
    };
    let (target, index) = w.borrow().app().map(|a| (a.global::<crate::Cal>().get_form_target().to_string(), a.global::<crate::Cal>().get_form_index())).unwrap_or_default();
    let reply = if target == "syl" {
        run(w, C::SyllabusUpsertClass { index: (index >= 0).then_some(index as usize), class: item })
    } else {
        run(w, C::AddCourseSessions { course_id: target.clone(), class: item })
    };
    match reply {
        CalendarReply::Error { message } => set_form_error(w, &form_message(&message)),
        _ => {
            if let Some(a) = w.borrow().app() {
                a.global::<crate::Cal>().set_modal(if target == "syl" { "syllabus" } else { "courses" }.into());
            }
        }
    }
}

/// Erreurs de formulaire du cœur (« MissingFields », « EndBeforeStart ») en texte.
fn form_message(m: &str) -> String {
    match m {
        "MissingFields" => t("syllabus-fill-required"),
        "EndBeforeStart" => t("syllabus-end-before-start"),
        other => other.to_string(),
    }
}

fn add_event(w: &Rc<RefCell<Win>>, name: &str, date: &str, time: &str, days: &str, duration: i32) {
    let days = parse_days(days);
    let form = ManualEventForm {
        name: name.trim().to_string(),
        repeats: !days.is_empty(),
        date: nc::time::parse_ymd(date.trim()),
        days,
        time: nc::time::parse_hhmm(time.trim()),
        duration_min: (duration > 0).then_some(duration as u32),
    };
    match run(w, C::AddManualEvent { form }) {
        CalendarReply::Error { message } => set_form_error(w, &message),
        _ => close_modal_all(),
    }
}

pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<crate::Cal>();
    g.set_enabled(true);
    on!(g, on_act, win, |verb, arg| act(&win, verb.as_str(), arg.as_str()));
    on!(g, on_add_event, win, |name, date, time, days, duration| add_event(&win, &name, &date, &time, &days, duration));
    on!(g, on_connect_ics, win, |url| {
        if let Some(a) = win.borrow().app() {
            a.global::<crate::Cal>().set_ics_error("".into());
        }
        run(&win, C::ConnectIcs { url: url.to_string() });
    });
    on!(g, on_add_course, win, |name| {
        if !name.trim().is_empty() {
            run(&win, C::AddCourse { name: name.trim().to_string() });
        }
    });
    on!(g, on_save_date, win, |title, kind, date, time| save_date(&win, &title, kind, &date, &time));
    on!(g, on_save_class, win, |title, days, start, end, location| save_class(&win, &title, &days, &start, &end, &location));
    on!(g, on_syl_set_name, win, |name| {
        let mut w = win.borrow_mut();
        let lib = &mut w.lib;
        with_state(|s| s.ctrl.dispatch(lib, C::SyllabusSetCourseName { name: name.to_string() }, nb_app::now_ms()));
    });
}

// ------------------------------------------------------------------ captures (`--shots`)

fn local_hm_offset(minutes: i64) -> (String, String) {
    let tz = with_state(|s| s.ctrl.tz).unwrap_or(nc::Tz::UTC);
    let ms = nb_app::now_ms() + minutes * 60_000;
    (nc::time::local_date(ms, tz).format("%Y-%m-%d").to_string(), local_hm(ms, tz))
}

/// Captures : calendrier local de démonstration (réunion qui commence, cours, échéance, un cours
/// avec séances et examen).
pub(crate) fn shot_seed(w: &Rc<RefCell<Win>>) {
    {
        let mut win = w.borrow_mut();
        ensure(&mut win);
    }
    let ev = |name: &str, minutes: i64, duration: u32| {
        let (date, time) = local_hm_offset(minutes);
        ManualEventForm { name: name.into(), repeats: false, date: nc::time::parse_ymd(&date), days: Vec::new(), time: nc::time::parse_hhmm(&time), duration_min: Some(duration) }
    };
    // Heure courante arrondie à la minute : la carte de rappel s'affiche (commencé il y a < 3 min).
    run(w, C::AddManualEvent { form: ev("Point d'équipe — projet de biologie", 0, 30) });
    run(w, C::AddManualEvent { form: ev("Chimie organique — TD", 150, 90) });
    run(w, C::AddManualEvent { form: ev("Rendu du rapport de stage", 300, 30) });
    if let CalendarReply::Created { id } = run(w, C::AddCourse { name: "Biologie cellulaire".into() }) {
        let t = |s: &str| nc::time::parse_hhmm(s).unwrap_or_default();
        run(
            w,
            C::AddCourseSessions {
                course_id: id.clone(),
                class: ClassItem { title: "Cours magistral".into(), weekdays: vec![0, 2], start: t("10:00"), end: t("11:15"), first_date: None, last_date: None, location: Some("Amphi B".into()), past: false },
            },
        );
        let (date, _) = local_hm_offset(10 * 24 * 60);
        run(w, C::AddExam { course_id: id, date: DateItem { title: "Partiel".into(), kind: EventKind::Exam, date: nc::time::parse_ymd(&date).unwrap_or_default(), time: Some(t("09:00")), duration_min: Some(120), include: true, past: false } });
    }
    push_all();
}

/// Captures : import d'un syllabus avec l'extraction que rendrait le serveur.
pub(crate) fn shot_syllabus(w: &Rc<RefCell<Win>>) {
    // Serveur « activé » le temps de l'import (sans réseau : les requêtes attendent le script).
    {
        let mut win = w.borrow_mut();
        let lib = &mut win.lib;
        with_state(|s| s.ctrl.dispatch(lib, C::SetServerEnabled { enabled: true }, nb_app::now_ms()));
    }
    start_syllabus(w, "BIO-210 — syllabus.pdf", b"%PDF-1.4 syllabus de demonstration".to_vec());
    let req = with_state(|s| {
        let i = s.parked.iter().rposition(|r| r.http.path.contains("syllabus"))?;
        Some(s.parked.remove(i))
    })
    .flatten();
    let Some(req) = req else { return };
    let (d1, _) = local_hm_offset(9 * 24 * 60);
    let (d2, _) = local_hm_offset(23 * 24 * 60);
    let (d3, _) = local_hm_offset(37 * 24 * 60);
    let body = format!(
        r#"{{"extraction_id":"ext-1","is_syllabus":true,"course":{{"name":"Biologie moléculaire (BIO-210)","meeting_time_line":"Mardi et jeudi, 14 h – 15 h 30, salle C-204"}},"classes":[{{"title":"Cours","weekdays":["tu","th"],"start_time":"14:00","end_time":"15:30","location":"Salle C-204"}},{{"title":"Travaux pratiques","weekdays":["fr"],"start_time":"09:00","end_time":"12:00","location":"Labo 3"}}],"events":[{{"title":"Quiz 1","type":"exam","date":"{d1}","time":"14:00"}},{{"title":"Rapport de TP","type":"deadline","date":"{d2}"}},{{"title":"Examen de mi-session","type":"exam","date":"{d3}","time":"14:00","duration_seconds":7200}}]}}"#
    );
    let mut win = w.borrow_mut();
    let lib = &mut win.lib;
    let now = nb_app::now_ms();
    with_state(|s| {
        s.ctrl.dispatch(lib, C::HttpResponse { id: req.id, status: 200, body: body.into_bytes(), content_type: Some("application/json".into()) }, now);
        // Relecture des événements : échec réseau (calendrier local seulement), puis serveur coupé.
        for r in std::mem::take(&mut s.parked) {
            s.ctrl.dispatch(lib, C::HttpResponse { id: r.id, status: 0, body: Vec::new(), content_type: None }, now);
        }
        s.ctrl.dispatch(lib, C::SetServerEnabled { enabled: false }, now);
    });
    drop(win);
    push_all();
}

/// Captures : vue rafraîchie (carte de rappel comprise).
pub(crate) fn shot_refresh() {
    push_all();
}

/// Captures : fenêtre de la carte de rappel, si elle est affichée.
pub(crate) fn shot_reminder(f: impl FnOnce(&slint::Window)) {
    let rw = with_state(|s| s.reminder.as_ref().map(|r| r.1.as_weak())).flatten();
    if let Some(rw) = rw.and_then(|w| w.upgrade()) {
        f(rw.window());
    }
}

/// Captures : ferme la carte de rappel (sans action sur l'événement).
pub(crate) fn shot_hide_reminder() {
    if let Some((_, rw)) = with_state(|s| s.reminder.take()).flatten() {
        let _ = rw.hide();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};

    /// Requête reçue par le serveur de test : (méthode, chemin, en-têtes, corps).
    type Seen = (String, String, Vec<String>, Vec<u8>);

    /// Petit serveur HTTP local : répond à une requête puis rend ce qu'il a reçu.
    fn serve_once(status: u16, body: &'static str) -> (String, std::thread::JoinHandle<Seen>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut line = String::new();
            r.read_line(&mut line).unwrap();
            let mut parts = line.split_whitespace();
            let (m, p) = (parts.next().unwrap().to_string(), parts.next().unwrap().to_string());
            let mut headers = Vec::new();
            let mut len = 0usize;
            loop {
                let mut h = String::new();
                r.read_line(&mut h).unwrap();
                let h = h.trim_end().to_string();
                if h.is_empty() {
                    break;
                }
                if let Some(v) = h.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
                headers.push(h);
            }
            let mut b = vec![0; len];
            r.read_exact(&mut b).unwrap();
            let reason = if status == 200 { "OK" } else { "Error" };
            write!(s, "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            (m, p, headers, b)
        });
        (url, h)
    }

    fn req(method: &str, path: &str, body: Option<&[u8]>, external: bool) -> CalendarRequest {
        CalendarRequest { id: 7, http: nc::api::HttpRequest { method: method.into(), path: path.into(), body: body.map(<[u8]>::to_vec), content_type: None }, external }
    }

    #[test]
    fn executor_sends_token_and_body_to_server() {
        let (url, h) = serve_once(200, r#"{"items":[]}"#);
        let (id, status, body, ct) = execute(&format!("{url}/"), "jeton", &req("POST", "/v1/calendar/events/query", Some(b"{\"a\":1}"), false));
        let (m, p, headers, sent) = h.join().unwrap();
        assert_eq!((id, status), (7, 200));
        assert_eq!(body, br#"{"items":[]}"#);
        assert_eq!(ct.as_deref(), Some("application/json"));
        assert_eq!((m.as_str(), p.as_str()), ("POST", "/v1/calendar/events/query"));
        assert!(headers.iter().any(|h| h == "authorization: Bearer jeton" || h == "Authorization: Bearer jeton"), "{headers:?}");
        assert_eq!(sent, b"{\"a\":1}");
    }

    #[test]
    fn executor_external_ics_has_no_token_and_reports_errors() {
        let (url, h) = serve_once(404, r#"{"error":{"code":"not_found"}}"#);
        let (_, status, _, _) = execute("http://ignored", "jeton", &req("GET", &format!("{url}/cal.ics"), None, true));
        let (_, p, headers, _) = h.join().unwrap();
        assert_eq!(status, 404);
        assert_eq!(p, "/cal.ics");
        assert!(!headers.iter().any(|h| h.to_ascii_lowercase().starts_with("authorization")), "{headers:?}");
        // Pas de serveur : échec réseau (statut 0).
        let (_, status, _, _) = execute("http://127.0.0.1:9", "", &req("GET", "/v1/calendar/connections", None, false));
        assert_eq!(status, 0);
    }

    #[test]
    fn day_and_form_helpers() {
        assert_eq!(parse_days("0,2,9,x,6,"), vec![0, 2, 6]);
        assert_eq!(local_hm(0, nc::Tz::UTC), "00:00");
        assert_eq!(local_hm(3_600_000 * 13 + 60_000 * 5, nc::Tz::Europe__Paris), "14:05");
        assert_eq!(form_message("EndBeforeStart"), nb_app::i18n::t("syllabus-end-before-start"));
    }
}

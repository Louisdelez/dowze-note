//! Services système (`dowze-note-sys`) : instance unique et liens `dowze-note://`, icône de la barre des
//! menus / zone de notification, ouverture de session, rester éveillé pendant l'enregistrement,
//! notifications système, mises à jour Velopack.
//!
//! Tout ce qui vient de l'OS arrive par **un seul** `EventSink`, relayé sur la boucle de Slint
//! (`invoke_from_event_loop`) puis traité par [`on_sys_event`].

use dowze_note_sys::autostart::{self, Autostart, AutostartStatus};
use dowze_note_sys::keep_awake::{KeepAwake, KeepAwakeOptions};
use dowze_note_sys::launch::{LaunchItem, LaunchRequest, LaunchSource};
use dowze_note_sys::notify::{Notification, NotificationAction, NotificationKind, Notifier};
use dowze_note_sys::tray::{Meeting, Tray, TrayAction, TrayConfig, TrayImage, TrayState};
use dowze_note_sys::update::{Channel, UpdateConfig, UpdateStatus, Updater};
use dowze_note_sys::{AppIdentity, EventSink, SysEvent};

use super::*;

/// Réglages (table `setting`).
const PREF_CHANNEL: &str = "dowzeNote.sys.update_channel";
const PREF_FEED: &str = "dowzeNote.sys.update_feed";
const PREF_TRAY: &str = "dowzeNote.sys.tray";
const PREF_KEEP_AWAKE: &str = "dowzeNote.sys.keep_awake";

#[derive(Default)]
struct SysState {
    sink: Option<EventSink>,
    tray: Option<Tray>,
    notifier: Option<Notifier>,
    updater: Option<Updater>,
    update: UpdateStatus,
    awake: Option<KeepAwake>,
    /// Réunions du jour (calendrier) pour le menu de l'icône.
    meetings: Vec<Meeting>,
    last_tray: f64,
    last_state: Option<TrayState>,
    /// Services actifs (désactivés pour les captures scriptées et les essais).
    enabled: bool,
}

thread_local! {
    static SYS: RefCell<SysState> = RefCell::new(SysState::default());
}

/// Identité partagée (identifiant, schéma `dowze-note`, GUID de l'icône).
pub fn identity() -> AppIdentity {
    AppIdentity::dowze_note()
}

fn pref_bool(key: &str, default: bool) -> bool {
    LibraryStore::setting(&client(), key).ok().flatten().and_then(|v| v.first().copied()).map(|b| b == 1).unwrap_or(default)
}

fn set_pref_bool(key: &str, on: bool) {
    let _ = LibraryStore::set_setting(&client(), key, &[u8::from(on)]);
}

fn channel() -> Channel {
    LibraryStore::setting(&client(), PREF_CHANNEL).ok().flatten().and_then(|v| String::from_utf8(v).ok()).and_then(|s| Channel::parse(&s)).unwrap_or(Channel::Stable)
}

/// Après `BackendSelector::select()` et la création du stockage : relais des événements,
/// gestionnaire d'ouverture macOS, notifications, mises à jour, puis (boucle lancée) l'icône.
/// `enabled = false` pour les captures scriptées : rien n'est installé.
pub fn install(enabled: bool) -> EventSink {
    let sink = EventSink::new(|e| {
        let _ = slint::invoke_from_event_loop(move || on_sys_event(e));
    });
    SYS.with(|s| {
        let mut s = s.borrow_mut();
        s.sink = Some(sink.clone());
        s.enabled = enabled;
    });
    if !enabled {
        return sink;
    }
    let id = identity();
    #[cfg(target_os = "macos")]
    if let Err(e) = dowze_note_sys::macos::install_open_handler(sink.clone(), &id.url_scheme) {
        eprintln!("ouverture de fichiers par le Finder indisponible : {e}");
    }
    let notifier = Notifier::new(&id, Default::default(), sink.clone()).ok();
    if let Some(n) = &notifier {
        n.request_authorization(|_| {});
    }
    SYS.with(|s| s.borrow_mut().notifier = notifier);
    restart_updater();
    // Icône : la boucle doit tourner (macOS).
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        if pref_bool(PREF_TRAY, true) {
            create_tray();
        }
    });
    // Horloge propre (vit aussi sans fenêtre) : rester éveillé, état de l'icône.
    let t = slint::Timer::default();
    t.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), tick);
    std::mem::forget(t);
    sink
}

/// (Re)crée le service de mises à jour pour le canal et le flux des réglages.
fn restart_updater() {
    let Some(sink) = SYS.with(|s| s.borrow().sink.clone()) else { return };
    let feed = LibraryStore::setting(&client(), PREF_FEED).ok().flatten().and_then(|v| String::from_utf8(v).ok()).filter(|s| !s.trim().is_empty());
    let status;
    let updater = match UpdateConfig::from_env(feed.as_deref(), channel()) {
        Some(cfg) => match Updater::new(&cfg, sink) {
            Ok(u) => {
                u.start_periodic(std::time::Duration::from_secs(4 * 3600));
                status = u.status();
                Some(u)
            }
            Err(st) => {
                status = st;
                None
            }
        },
        None => {
            status = UpdateStatus::Disabled;
            None
        }
    };
    SYS.with(|s| {
        let mut s = s.borrow_mut();
        s.updater = updater;
        s.update = status;
    });
}

/// Image de l'icône : plume oblique et point d'encre (dessinée ici, 36 × 36, modèle noir).
fn tray_image() -> TrayImage {
    let n = 36u32;
    let mut px = vec![0u8; (n * n * 4) as usize];
    let mut put = |x: f32, y: f32, a: f32| {
        let (xi, yi) = (x as i32, y as i32);
        if xi >= 0 && yi >= 0 && (xi as u32) < n && (yi as u32) < n {
            let i = ((yi as u32 * n + xi as u32) * 4) as usize;
            px[i + 3] = px[i + 3].max((a.clamp(0.0, 1.0) * 255.0) as u8);
        }
    };
    // Trait épais de (9, 27) à (27, 9), bout arrondi, et point en bas à gauche.
    let (ax, ay, bx, by) = (11.0f32, 25.0f32, 27.0f32, 9.0f32);
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((fx - ax) * dx + (fy - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            let (qx, qy) = (ax + t * dx - fx, ay + t * dy - fy);
            let d = (qx * qx + qy * qy).sqrt();
            let w = 2.2 + 1.6 * t; // la plume s'élargit vers le haut
            put(fx, fy, w + 0.5 - d);
            let dd = ((fx - 7.0).powi(2) + (fy - 29.0).powi(2)).sqrt();
            put(fx, fy, 3.0 - dd);
        }
    }
    TrayImage::from_rgba(px, n, n).expect("taille de l'icône")
}

fn create_tray() {
    let Some(sink) = SYS.with(|s| s.borrow().sink.clone()) else { return };
    let cfg = TrayConfig { icon: tray_image(), icon_is_template: cfg!(target_os = "macos"), labels: Default::default() };
    match Tray::new(&identity(), cfg, sink) {
        Ok(t) => SYS.with(|s| {
            let mut s = s.borrow_mut();
            s.tray = Some(t);
            s.last_state = None;
        }),
        Err(e) => eprintln!("icône de la barre des menus indisponible : {e}"),
    }
    refresh_tray(true);
}

/// L'icône est voulue (réglage) : un lancement à l'ouverture de session peut rester sans fenêtre.
pub fn tray_wanted() -> bool {
    SYS.with(|s| s.borrow().enabled) && pref_bool(PREF_TRAY, true)
}

/// L'icône est active (fermer la dernière fenêtre ne quitte pas l'app).
pub fn tray_active() -> bool {
    SYS.with(|s| s.borrow().tray.is_some())
}

/// Réunions du jour pour le menu de l'icône (fournies par le calendrier).
pub fn set_meetings(m: Vec<Meeting>) {
    SYS.with(|s| s.borrow_mut().meetings = m);
    refresh_tray(true);
}

/// Tour d'horloge (boucle des fenêtres) : garde « rester éveillé », état de l'icône (30 s ou
/// changement), réglages affichés.
pub fn tick() {
    let recording = audio_ui::is_recording();
    let (enabled, has_guard) = SYS.with(|s| (s.borrow().enabled, s.borrow().awake.is_some()));
    if enabled {
        let want = recording && pref_bool(PREF_KEEP_AWAKE, true);
        if want && !has_guard {
            let g = KeepAwake::acquire("Dowze Note", &tr("desktop-sys-enregistrement-audio-cours"), KeepAwakeOptions { display: false }).ok();
            SYS.with(|s| s.borrow_mut().awake = g);
        } else if !want && has_guard {
            SYS.with(|s| s.borrow_mut().awake = None);
        }
    }
    refresh_tray(false);
}

fn refresh_tray(force: bool) {
    let now = mono_ms();
    let recording = audio_ui::is_recording();
    SYS.with(|s| {
        let mut s = s.borrow_mut();
        if s.tray.is_none() {
            return;
        }
        let state = TrayState { recording, meetings: s.meetings.clone(), update: s.update.clone(), show_new_window: true };
        let changed = s.last_state.as_ref() != Some(&state);
        if !force && !changed && now - s.last_tray < 30_000.0 {
            return;
        }
        s.last_tray = now;
        if let Some(t) = s.tray.as_mut() {
            let _ = t.update(&state);
        }
        s.last_state = Some(state);
    });
}

/// Notification « Transcription terminée » (bouton « Ouvrir la note »).
pub fn notify_transcription_done(note_id: &str, title: &str) {
    let n = Notification {
        kind: NotificationKind::TranscriptionDone { note_id: note_id.to_string() },
        title: tr("desktop-sys-transcription-terminee"),
        body: if title.is_empty() { tr("desktop-sys-enregistrement-transcrit") } else { tr1("desktop-sys-transcrite", title) },
    };
    show_notification(&n);
}

/// Notification « La réunion commence » (boutons « Enregistrer », « Ouvrir la note ») ; utilisée
/// par la carte de rappel du calendrier.
pub fn notify_meeting(meeting_id: &str, title: &str, body: &str) {
    let n = Notification { kind: NotificationKind::MeetingReminder { meeting_id: meeting_id.to_string() }, title: title.to_string(), body: body.to_string() };
    show_notification(&n);
}

fn show_notification(n: &Notification) {
    SYS.with(|s| {
        if let Some(notifier) = s.borrow().notifier.as_ref() {
            if let Err(e) = notifier.show(n) {
                eprintln!("notification impossible : {e}");
            }
        }
    });
}

// ------------------------------------------------------------------ événements

fn front_window() -> Option<Rc<RefCell<Win>>> {
    phase2::active_window().or_else(|| WINDOWS.with(|ws| ws.borrow().first().cloned()))
}

/// Fenêtre au premier plan (en ouvre une s'il n'y en a plus).
fn bring_front() -> Option<Rc<RefCell<Win>>> {
    let w = match front_window() {
        Some(w) => w,
        None => open_window(None, &Options::default()).ok()?,
    };
    if let Some(a) = w.borrow().app() {
        let _ = a.show();
        use slint::winit_030::WinitWindowAccessor;
        a.window().with_winit_window(|ww| ww.focus_window());
    }
    Some(w)
}

/// Point d'entrée unique des événements système (sur le fil de l'UI).
pub fn on_sys_event(e: SysEvent) {
    match e {
        SysEvent::Tray(a) => tray_action(a),
        SysEvent::Notification(r) => match (r.kind, r.action) {
            (_, NotificationAction::Dismissed) => {}
            (NotificationKind::TranscriptionDone { note_id }, _) => open_note_front(&note_id),
            (NotificationKind::MeetingReminder { meeting_id }, action) => meeting_action(&meeting_id, action == NotificationAction::Record),
            _ => {
                bring_front();
            }
        },
        SysEvent::Launch(r) => handle_launch(r),
        SysEvent::Update(st) => {
            SYS.with(|s| s.borrow_mut().update = st);
            refresh_tray(true);
            for w in WINDOWS.with(|ws| ws.borrow().clone()) {
                push_settings(&w.borrow());
            }
        }
    }
}

fn open_note_front(id: &str) {
    if let Some(w) = bring_front() {
        w.borrow_mut().open_note(id, 0);
    }
}

fn tray_action(a: TrayAction) {
    match a {
        TrayAction::IconActivated | TrayAction::OpenApp => {
            bring_front();
        }
        TrayAction::NewNote => {
            if let Some(w) = bring_front() {
                menu(&w, "new-note");
            }
        }
        TrayAction::StartRecording => {
            if let Some(w) = bring_front() {
                if !audio_ui::is_recording() {
                    menu(&w, "record-note");
                }
            }
        }
        TrayAction::StopRecording => {
            if audio_ui::is_recording() {
                if let Some(w) = front_window() {
                    audio_ui::toggle_record(&w);
                }
            }
        }
        TrayAction::NewWindow => {
            let _ = open_window(None, &Options::default());
        }
        TrayAction::OpenMeeting(id) => meeting_action(&id, false),
        TrayAction::Settings => {
            if let Some(w) = bring_front() {
                menu(&w, "settings");
            }
        }
        TrayAction::CheckForUpdates => check_updates(),
        TrayAction::RestartToUpdate => restart_to_update(),
        TrayAction::Quit => close_all_windows(),
        TrayAction::QuitCompletely => quit_completely(),
    }
}

/// Réunion choisie dans le menu de l'icône ou dans une notification. Branché par le calendrier
/// (note de la réunion) ; en attendant : ouvrir l'app et, si demandé, enregistrer.
fn meeting_action(meeting_id: &str, record: bool) {
    let Some(w) = bring_front() else { return };
    if !meeting_hook(&w, meeting_id, record) && record && !audio_ui::is_recording() {
        menu(&w, "record-note");
    }
}

/// Crochet du calendrier : note de l'événement (et enregistrement) ; vrai si traité.
fn meeting_hook(w: &Rc<RefCell<Win>>, meeting_id: &str, record: bool) -> bool {
    calendar_ui::meeting(w, meeting_id, record)
}

/// Ferme les fenêtres ; l'app continue tant que l'icône vit (spec 46 §4.1).
pub fn close_all_windows() {
    let wins = WINDOWS.with(|ws| ws.borrow().clone());
    for w in &wins {
        if !audio_ui::may_close(&mut w.borrow_mut()) {
            return;
        }
    }
    for w in wins {
        menu(&w, "close-window");
    }
}

fn quit_completely() {
    if audio_ui::is_recording() {
        if let Some(w) = bring_front() {
            w.borrow_mut().toast(&tr("desktop-sys-arretez-enregistrement-avant-quitter"));
        }
        return;
    }
    SYS.with(|s| {
        let s = s.borrow();
        if let Some(u) = s.updater.as_ref() {
            if matches!(s.update, UpdateStatus::Ready { .. }) {
                let _ = u.apply_on_exit();
            }
        }
    });
    let _ = slint::quit_event_loop();
}

fn check_updates() {
    SYS.with(|s| {
        if let Some(u) = s.borrow().updater.as_ref() {
            u.check_and_download();
        }
    });
}

fn restart_to_update() {
    // Spec 46 §4.5 : pas de redémarrage pendant un enregistrement.
    if audio_ui::is_recording() {
        if let Some(w) = bring_front() {
            w.borrow_mut().toast(&tr("desktop-sys-arretez-enregistrement-avant-redemarrer-mettre"));
        }
        return;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    SYS.with(|s| {
        if let Some(u) = s.borrow().updater.as_ref() {
            if let Err(e) = u.restart_to_update(&args) {
                eprintln!("mise à jour impossible : {e}");
            }
        }
    });
}

/// Arguments du lancement, second lancement (instance unique), fichiers et liens du Finder.
pub fn handle_launch(r: LaunchRequest) {
    if r.items.is_empty() {
        if r.source != LaunchSource::CommandLine {
            bring_front();
        }
        return;
    }
    let mut files = Vec::new();
    for item in r.items {
        match item {
            LaunchItem::Note(n) => open_note_front(&n.id),
            LaunchItem::Url(u) => open_link(&u),
            LaunchItem::File(f) => files.push(f.path),
        }
    }
    if !files.is_empty() {
        if let Some(w) = bring_front() {
            phase2::import_dropped(&w, files);
        }
    }
}

/// Liens `dowze-note://…` : un seul aiguillage (calendrier, paiement, consentement d'une app d'IA).
pub fn open_link(url: &str) {
    let Some(w) = bring_front() else { return };
    let rest = url.strip_prefix("dowze-note://").unwrap_or(url);
    if rest.starts_with("calendar-connected") {
        calendar_link(&w, url);
    } else if rest.starts_with("billing/") {
        billing_link(&w, url);
    } else if rest.starts_with("mcp-consent") {
        learn_open_link(&w, url);
    } else {
        w.borrow_mut().toast(&tr("desktop-sys-lien-non-reconnu"));
    }
}

/// `dowze-note://calendar-connected…` : retour de la connexion d'un calendrier (OAuth).
fn calendar_link(w: &Rc<RefCell<Win>>, url: &str) {
    calendar_ui::oauth_returned(w, url);
}

/// `dowze-note://billing/success…` ou `…/cancel` : retour de Stripe Checkout (activation, puis
/// confirmation « Bienvenue dans … »).
fn billing_link(w: &Rc<RefCell<Win>>, url: &str) {
    super::billing_ui::stripe_returned(w, url);
}

// ------------------------------------------------------------------ réglages « Système »

fn autostart_label(st: &Result<AutostartStatus, String>) -> (bool, String) {
    match st {
        Ok(AutostartStatus::Enabled) => (true, String::new()),
        Ok(AutostartStatus::Disabled) => (false, String::new()),
        Ok(AutostartStatus::DisabledBySystem) => (false, tr("desktop-sys-desactivee-reglages-systeme")),
        Ok(AutostartStatus::RequiresApproval) => (true, tr("desktop-sys-autoriser-reglages-systeme-general-ouverture")),
        Err(e) => (false, tr1("desktop-sys-indisponible", e)),
    }
}

fn update_label(st: &UpdateStatus) -> String {
    match st {
        UpdateStatus::NotInstalled(_) => tr("desktop-sys-mises-jour-gerees-hors-encre"),
        UpdateStatus::Disabled => tr("desktop-sys-aucun-flux-mises-jour-configure"),
        UpdateStatus::Idle => tr("desktop-sys-pas-encore-verifie"),
        UpdateStatus::Checking => tr("desktop-sys-recherche-mises-jour"),
        UpdateStatus::UpToDate => tr("desktop-sys-encre-jour"),
        UpdateStatus::Downloading { percent } => tr1("desktop-sys-telechargement-mise-jour", percent),
        UpdateStatus::Ready { version } => tr1("desktop-sys-version-prete-redemarrer-installer", version),
        UpdateStatus::Failed(m) => tr1("desktop-sys-echec-mise-jour", m),
    }
}

/// Recopie les réglages « Système » dans le global `Sys`.
pub fn push_settings(win: &Win) {
    let Some(a) = win.app() else { return };
    let g = a.global::<crate::Sys>();
    let st = Autostart::new(&identity()).status().map_err(|e| e.to_string());
    let (on, label) = autostart_label(&st);
    g.set_autostart(on);
    g.set_autostart_note(label.into());
    g.set_needs_approval(matches!(st, Ok(AutostartStatus::RequiresApproval)));
    let (update, active) = SYS.with(|s| (s.borrow().update.clone(), s.borrow().enabled));
    g.set_update_label(update_label(&update).into());
    g.set_update_ready(matches!(update, UpdateStatus::Ready { .. }));
    g.set_can_check(matches!(update, UpdateStatus::Idle | UpdateStatus::UpToDate | UpdateStatus::Failed(_)));
    g.set_channel(if channel() == Channel::Beta { 1 } else { 0 });
    g.set_tray(pref_bool(PREF_TRAY, true));
    g.set_keep_awake(pref_bool(PREF_KEEP_AWAKE, true));
    g.set_services(active);
}

pub fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<crate::Sys>();
    on!(g, on_set_autostart, win, |on| {
        if let Err(e) = Autostart::new(&identity()).set(on) {
            win.borrow_mut().toast(&tr1("desktop-sys-ouverture-session", e));
        }
        push_settings(&win.borrow());
    });
    on!(g, on_open_login_settings, win, | | {
        autostart::open_system_settings();
        let _ = &win;
    });
    on!(g, on_set_channel, win, |c| {
        let name = if c == 1 { "beta" } else { "stable" };
        let _ = LibraryStore::set_setting(&win.borrow().lib.store, PREF_CHANNEL, name.as_bytes());
        if SYS.with(|s| s.borrow().enabled) {
            restart_updater();
        }
        push_settings(&win.borrow());
    });
    on!(g, on_check_updates, win, | | {
        check_updates();
        push_settings(&win.borrow());
    });
    on!(g, on_restart_update, win, | | {
        let _ = &win;
        restart_to_update();
    });
    on!(g, on_set_tray, win, |on| {
        set_pref_bool(PREF_TRAY, on);
        if SYS.with(|s| s.borrow().enabled) {
            if on && !tray_active() {
                create_tray();
            } else if !on {
                SYS.with(|s| s.borrow_mut().tray = None);
                // Spec 41 : sans icône, pas d'ouverture de session (l'app vivrait sans fenêtre).
                let _ = Autostart::new(&identity()).set(false);
            }
        }
        push_settings(&win.borrow());
    });
    on!(g, on_set_keep_awake, win, |on| {
        set_pref_bool(PREF_KEEP_AWAKE, on);
        push_settings(&win.borrow());
    });
}

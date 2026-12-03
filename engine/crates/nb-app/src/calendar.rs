//! Calendrier et réunions (fonction `calendar`, phase 5) : état de connexion, bloc « À venir »,
//! cours et examens, carte de rappel avant réunion, « nouvelle note pour cet événement »,
//! import de syllabus. Logique dans `nb-calendar` ; ici, le contrôleur des coquilles.
//!
//! Sans E/S : le contrôleur produit des requêtes ([`CalendarController::take_requests`]) que la
//! coquille exécute avec son client HTTP (base du serveur + jeton, ou URL absolue pour un flux
//! ICS lu par le client), puis rend la réponse par [`CalendarCommand::HttpResponse`]. Hors ligne
//! ou sans serveur, les événements locaux (ajoutés à la main, cours, flux ICS lu par le client)
//! restent utilisables.
//!
//! Persistance : la tranche `calendar` (etats-ui §5.1) dans le réglage `calendar.state` de
//! `nb-store`.

use std::collections::BTreeMap;

/// Types du calendrier pour les coquilles (formulaires, vues).
pub use nb_calendar;

use nb_calendar::agenda::{self, CalendarState, DayView, EventGroup, IcsLink, ManualEventForm, ManualOp, UpcomingItem};
use nb_calendar::api::{self, Connection, HttpRequest, IcsSubscription};
use nb_calendar::ics::{self, IcsError};
use nb_calendar::notes::{self, FolderStep, NotePlan};
use nb_calendar::reminder::{MuteReason, RecordIntent, ReminderCard, ReminderScheduler};
use nb_calendar::syllabus::{self, ClassItem, DateItem, Failure, ImportSource, Phase, Review, SyllabusImport};
use nb_calendar::{Course, Event, EventKind, EventTime, Occurrence, Persona, SourceKind, Tz, Zone};
use nb_store::OrganizerKind;
use serde::{Deserialize, Serialize};

use crate::library::{Collection, LibraryController};
use crate::store::{LibraryStore, NoteStore};
use crate::types::{new_uuid, uuid_of, Color};

/// Fenêtre d'événements demandée au serveur : hier → dans 14 jours.
pub const WINDOW_PAST_MS: i64 = 86_400_000;
pub const WINDOW_FUTURE_MS: i64 = 14 * 86_400_000;

/// État de la connexion (etats-ui §5.1).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ConnectionState {
    #[default]
    Unknown,
    Disconnected,
    /// Parcours OAuth en cours (« Terminez la connexion dans votre navigateur »).
    Connecting { provider: String },
    Connected,
    /// `scope_declined` ou `other`.
    Error { reason: String },
}

/// État affiché du bloc calendrier de l'Accueil (écran 49 §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeState {
    /// `calendarEmptyState*` : connecter.
    NotConnected,
    /// « Pas de calendrier » : ajouter les miens / importer un syllabus.
    NoCalendar,
    /// `calendarLoadingEvents`.
    Loading,
    /// `calendarNoEvents*`.
    NoEvents,
    /// `calendarNoEventAccess*` : compte connecté sans la case agenda.
    NoAccess,
    /// `calendarReconnect*` : jeton révoqué.
    Reconnect,
    /// `calendarLoadFailed*`.
    LoadFailed,
    /// Liste des événements.
    Ready,
}

/// Toasts et avis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CalendarNotice {
    /// `calendarSyncComplete`.
    SyncComplete,
    /// `calendarSyncFailed`.
    SyncFailed,
    /// `calendarDisconnectFailed`.
    DisconnectFailed,
    /// Erreur du dialogue ICS (`calendarLinkInvalidUrl`, `calendarLinkNotACalendar`,
    /// `calendarLinkConnectFailed`).
    IcsError { error: IcsError },
    /// ICS connecté (« Connecté à {{host}} »).
    IcsConnected { host: String },
    /// `desktopCalendarGateConnectError`.
    ConnectFailed,
    /// Microsoft : rappel de révocation côté compte (`calendarMicrosoftRevokeHint*`).
    MicrosoftRevokeHint,
}

/// Ligne de cours (gestion des cours et examens).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CourseRow {
    pub course: Course,
    pub folder_id: Option<String>,
    /// « lun, mer · 10:00–11:15 » pour chaque série de séances.
    pub sessions: Vec<String>,
    pub exams: Vec<ExamRow>,
}

/// Examen ou échéance d'un cours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExamRow {
    pub uid: String,
    pub title: String,
    pub kind: EventKind,
    pub start_ms: i64,
    pub all_day: bool,
}

/// Vue de l'import de syllabus.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyllabusView {
    pub phase: Phase,
    pub file_name: Option<String>,
    pub review: Option<Review>,
    pub banner: Option<syllabus::Banner>,
    pub course_color: Option<u32>,
    pub can_report: bool,
    pub failure: Option<syllabus::FailureView>,
    pub submit_failed: bool,
}

/// Vue complète du calendrier pour les coquilles (sérialisable en JSON pour les coquilles DOM).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CalendarView {
    pub connection: ConnectionState,
    pub connections: Vec<Connection>,
    pub ics: Option<IcsLink>,
    pub home: HomeState,
    pub persona: Persona,
    /// Jour affiché (pagination jour par jour).
    pub day: DayView,
    /// Prochaines occurrences (widget « À venir »).
    pub upcoming: Vec<UpcomingItem>,
    /// « Mettre à jour les événements ».
    pub groups: Vec<EventGroup>,
    pub courses: Vec<CourseRow>,
    pub reminder: Option<ReminderCard>,
    /// Prochain réveil de la carte de rappel.
    pub next_wake_ms: Option<i64>,
    pub syllabus: SyllabusView,
    pub gate_passed: bool,
    pub syncing: bool,
    pub last_fetched_ms: Option<i64>,
}

/// Requête à exécuter par la coquille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarRequest {
    pub id: u64,
    /// `path` relatif au serveur Dowze Note, sauf si `external` (URL absolue d'un flux ICS lu par le
    /// client : suivre au plus 5 redirections https, 20 s, 5 Mo).
    pub http: HttpRequest,
    pub external: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Purpose {
    Connections,
    Events,
    IcsList,
    Start { provider: String },
    DeleteConnection,
    IcsSubscribe { host: String },
    IcsDelete,
    IcsExternal { url: String, host: String },
    Sync,
    Link,
    Syllabus { attempt: u32 },
    /// Événement manuel envoyé au serveur (uid local).
    ManualCreate { uid: String },
    ManualDelete { server_id: String },
}

/// Commandes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum CalendarCommand {
    /// Fuseau IANA de l'appareil.
    SetTimezone { name: String },
    SetPersona { persona: Persona },
    /// Active les requêtes au serveur (compte connecté).
    SetServerEnabled { enabled: bool },
    /// Relit connexions, flux et événements.
    Refresh,
    /// `Connecter` (Google, Microsoft) : réponse [`CalendarReply::OpenUrl`].
    Connect { provider: String, return_to: Option<String> },
    /// Retour du navigateur (`dowze-note://calendar-connected[?error=…]`).
    OAuthReturned { url: String },
    Disconnect { connection_id: String },
    /// Dialogue « Ajouter l'URL d'un calendrier ».
    ConnectIcs { url: String },
    DisconnectIcs,
    /// Menu ⋯ → Synchroniser.
    SyncNow,
    /// « Je n'ai pas de calendrier ».
    ChooseNoCalendar,
    AddManualEvent { form: ManualEventForm },
    RemoveEvent { uid: String },
    /// « Enregistrer les modifications » de « Mettre à jour les événements ».
    ApplySelection { selection: Vec<(String, bool)> },
    /// Cloche d'une série.
    SetNotify { group_key: String, on: bool },
    /// Pagination du bloc « À venir ».
    ShowDay { offset: i64 },
    /// « Démarrer une note » / « Ouvrir la note » : réponse [`CalendarReply::Note`].
    NewNoteForEvent { event_key: String },
    // Cours et examens.
    AddCourse { name: String },
    RenameCourse { course_id: String, name: String },
    RemoveCourse { course_id: String },
    AddCourseSessions { course_id: String, class: ClassItem },
    AddExam { course_id: String, date: DateItem },
    /// Crée (une fois) le dossier du cours.
    CourseFolder { course_id: String },
    // Carte de rappel.
    ReminderTick,
    ReminderDismiss,
    /// « Enregistrer » : note ouverte ou créée + enregistrement + lien de réunion.
    ReminderRecord,
    ReminderJoin,
    ReminderMute { reason: MuteReason },
    // Import de syllabus.
    SyllabusStart { source: ImportSource, file_name: String, bytes: Vec<u8> },
    SyllabusRetry,
    SyllabusSetCourseName { name: String },
    SyllabusUpsertClass { index: Option<usize>, class: ClassItem },
    SyllabusUpsertDate { index: Option<usize>, date: DateItem },
    SyllabusToggleDate { index: usize },
    SyllabusRemoveClass { index: usize },
    SyllabusRemoveDate { index: usize },
    /// « Ajouter le cours ».
    SyllabusSubmit,
    SyllabusClose,
    /// Message WebSocket `notify` (JSON).
    ServerNotify { json: String },
    /// Réponse d'une requête (`status = 0` : échec réseau).
    HttpResponse { id: u64, status: u16, body: Vec<u8>, content_type: Option<String> },
}

/// Réponses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CalendarReply {
    Ok,
    /// Ouvrir dans le navigateur (OAuth).
    OpenUrl { url: String },
    /// Note de l'événement : ouvrir `note_id` (créée si `created`).
    Note { note_id: String, created: bool, folder_id: Option<String>, action_items_heading: Option<String> },
    /// « Enregistrer » depuis la carte : ouvrir la note, démarrer l'enregistrement, ouvrir le lien.
    Record { note_id: String, intent: RecordIntent },
    /// « Rejoindre » : ouvrir le lien.
    Join { url: Option<String> },
    Created { id: String },
    Error { message: String },
}

/// Contrôleur.
pub struct CalendarController {
    pub state: CalendarState,
    pub tz: Tz,
    connection: ConnectionState,
    connections: Vec<Connection>,
    ics_subs: Vec<IcsSubscription>,
    remote: Vec<Occurrence>,
    loading: bool,
    load_failed: bool,
    syncing: bool,
    server_enabled: bool,
    day_offset: i64,
    reminders: ReminderScheduler,
    reminder: Option<ReminderCard>,
    next_wake: Option<i64>,
    syllabus: SyllabusImport,
    /// Dernière requête d'extraction (« Réessayer » la renvoie : le serveur reconnaît le
    /// document et rend l'extraction déjà faite).
    syllabus_req: Option<syllabus::ExtractRequest>,
    next_id: u64,
    pending: BTreeMap<u64, Purpose>,
    outbox: Vec<CalendarRequest>,
    notices: Vec<CalendarNotice>,
    /// Événements supprimés pendant que leur création était en vol.
    deleted_in_flight: std::collections::BTreeSet<String>,
    pub revision: u64,
}

fn err(m: impl Into<String>) -> CalendarReply {
    CalendarReply::Error { message: m.into() }
}

impl CalendarController {
    /// Contrôleur lu depuis les réglages de la bibliothèque.
    pub fn load(store: &dyn LibraryStore) -> Self {
        let state = store.setting(CalendarState::KEY).ok().flatten().map(|b| CalendarState::from_bytes(&b)).unwrap_or_default();
        let remote = state.cached_remote.clone();
        CalendarController {
            state,
            tz: Tz::UTC,
            connection: ConnectionState::Unknown,
            connections: Vec::new(),
            ics_subs: Vec::new(),
            remote,
            loading: false,
            load_failed: false,
            syncing: false,
            server_enabled: false,
            day_offset: 0,
            reminders: ReminderScheduler::default(),
            reminder: None,
            next_wake: None,
            syllabus: SyllabusImport::default(),
            syllabus_req: None,
            next_id: 1,
            pending: BTreeMap::new(),
            outbox: Vec::new(),
            notices: Vec::new(),
            deleted_in_flight: Default::default(),
            revision: 0,
        }
    }

    fn save(&mut self, store: &dyn LibraryStore) {
        self.state.cached_remote = self.remote.clone();
        let _ = store.set_setting(CalendarState::KEY, &self.state.to_bytes());
        self.revision += 1;
    }

    fn send(&mut self, http: HttpRequest, purpose: Purpose) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let external = matches!(purpose, Purpose::IcsExternal { .. });
        self.pending.insert(id, purpose);
        self.outbox.push(CalendarRequest { id, http, external });
        id
    }

    /// Requêtes à exécuter (vidées).
    pub fn take_requests(&mut self) -> Vec<CalendarRequest> {
        std::mem::take(&mut self.outbox)
    }

    /// Prochaine échéance de la carte de rappel (`ReminderTick` à rejouer à cet instant).
    pub fn next_wake_ms(&self) -> Option<i64> {
        self.next_wake
    }

    /// Avis à afficher (vidés).
    pub fn take_notices(&mut self) -> Vec<CalendarNotice> {
        std::mem::take(&mut self.notices)
    }

    fn window(now: i64) -> (i64, i64) {
        (now - WINDOW_PAST_MS, now + WINDOW_FUTURE_MS)
    }

    /// Occurrences de la fenêtre (serveur + locales).
    pub fn occurrences(&self, now: i64) -> Vec<Occurrence> {
        let (from, to) = Self::window(now);
        let hidden = self.hidden_server_ids();
        let remote: Vec<Occurrence> = if hidden.is_empty() {
            self.remote.clone()
        } else {
            self.remote.iter().filter(|o| agenda::manual_server_id(o).is_none_or(|id| !hidden.contains(id))).cloned().collect()
        };
        let mut occ = self.state.occurrences(&remote, from, to, self.tz);
        // Catégorie des occurrences du serveur sans `kind` : déduite ici.
        for o in occ.iter_mut().filter(|o| o.kind == EventKind::Other && o.source != SourceKind::Manual) {
            o.kind = nb_calendar::model::infer_kind(&o.title, o.series_key.is_some(), o.join_url.is_some(), o.attendees_count, self.state.persona);
        }
        occ
    }

    fn refresh(&mut self, now: i64) {
        if !self.server_enabled {
            return;
        }
        self.loading = true;
        self.send(api::req::connections(), Purpose::Connections);
        self.send(api::req::ics_subscriptions(), Purpose::IcsList);
        let (from, to) = Self::window(now);
        self.send(api::req::events(from, to), Purpose::Events);
        self.flush_manual();
    }

    /// Envoie les opérations en attente sur les événements manuels (une seule requête en vol
    /// par opération) ; sans serveur configuré, rien ne part.
    fn flush_manual(&mut self) {
        if !self.server_enabled {
            return;
        }
        for op in self.state.manual_outbox.clone() {
            match op {
                ManualOp::Create { uid } => {
                    if self.pending.values().any(|p| matches!(p, Purpose::ManualCreate { uid: u } if *u == uid)) {
                        continue;
                    }
                    let Some(e) = self.state.manual_events.iter().find(|e| e.uid == uid) else { continue };
                    let body = api::req::manual_body(e, self.tz);
                    self.send(api::req::manual_create(&body), Purpose::ManualCreate { uid });
                }
                ManualOp::Delete { server_id } => {
                    if self.pending.values().any(|p| matches!(p, Purpose::ManualDelete { server_id: s } if *s == server_id)) {
                        continue;
                    }
                    self.send(api::req::manual_delete(&server_id), Purpose::ManualDelete { server_id });
                }
            }
        }
    }

    /// Identifiants du serveur représentés localement (copie locale affichée) ou en cours de
    /// suppression : leurs occurrences distantes sont écartées.
    fn hidden_server_ids(&self) -> std::collections::BTreeSet<String> {
        let mut ids: std::collections::BTreeSet<String> = self.state.manual_server_ids.values().cloned().collect();
        ids.extend(self.state.manual_outbox.iter().filter_map(|op| match op {
            ManualOp::Delete { server_id } => Some(server_id.clone()),
            ManualOp::Create { .. } => None,
        }));
        ids
    }

    /// Après une relecture complète de la fenêtre : un événement local déjà envoyé dont le
    /// serveur ne rend plus aucune occurrence alors qu'il en aurait dans la fenêtre a été
    /// supprimé sur un autre appareil ; il disparaît ici aussi.
    fn reconcile_manual(&mut self, now: i64) {
        let (from, to) = Self::window(now);
        let present: std::collections::BTreeSet<String> = self.remote.iter().filter_map(|o| agenda::manual_server_id(o).map(String::from)).collect();
        let gone: Vec<String> = self
            .state
            .manual_server_ids
            .iter()
            .filter(|(uid, sid)| {
                !present.contains(*sid)
                    && self.state.manual_events.iter().find(|e| e.uid == **uid).is_some_and(|e| !e.occurrences(from, to, self.tz, self.state.persona).is_empty())
            })
            .map(|(uid, _)| uid.clone())
            .collect();
        for uid in gone {
            self.state.manual_server_ids.remove(&uid);
            self.state.remove_local(&uid);
        }
    }

    fn has_source(&self) -> bool {
        self.connections.iter().any(|c| c.health != "revoked") || self.state.ics_link.is_some()
    }

    fn home(&self, occ: &[Occurrence]) -> HomeState {
        if self.connections.iter().any(|c| c.health == "revoked") {
            return HomeState::Reconnect;
        }
        if self.connections.iter().any(|c| c.health == "no_access") {
            return HomeState::NoAccess;
        }
        let has_local = !self.state.manual_events.is_empty() || !self.state.course_events.is_empty();
        // Connexions pas encore lues : chargement.
        if self.loading && self.connection == ConnectionState::Unknown && !has_local {
            return HomeState::Loading;
        }
        if !self.has_source() && !has_local {
            return if self.state.has_chosen_no_calendar { HomeState::NoCalendar } else { HomeState::NotConnected };
        }
        if self.loading && self.state.last_fetched_ms.is_none() {
            return HomeState::Loading;
        }
        if self.load_failed && self.remote.is_empty() && !has_local {
            return HomeState::LoadFailed;
        }
        if occ.is_empty() {
            return HomeState::NoEvents;
        }
        HomeState::Ready
    }

    /// Vue courante.
    pub fn view(&mut self, now: i64) -> CalendarView {
        let occ = self.occurrences(now);
        let plan = self.reminders.plan(&self.state, &occ, now);
        self.reminder = plan.card.clone();
        self.next_wake = plan.next_wake_ms;
        let courses = self
            .state
            .courses
            .iter()
            .map(|c| CourseRow {
                course: c.clone(),
                folder_id: self.state.created_folders.get(&c.id).cloned(),
                sessions: self
                    .state
                    .course_events
                    .iter()
                    .filter(|e| e.course_id.as_deref() == Some(c.id.as_str()) && e.rrule.is_some())
                    .map(|e| {
                        let t = |x: &EventTime| nb_calendar::time::hhmm(x.local().time());
                        format!("{} · {}–{}", e.recurrence_label().unwrap_or_default(), t(&e.start), e.end.as_ref().map(t).unwrap_or_default())
                    })
                    .collect(),
                exams: self
                    .state
                    .course_events
                    .iter()
                    .filter(|e| e.course_id.as_deref() == Some(c.id.as_str()) && e.rrule.is_none())
                    .map(|e| ExamRow { uid: e.uid.clone(), title: e.title.clone(), kind: e.kind.unwrap_or(EventKind::Exam), start_ms: e.start.to_utc_ms(self.tz), all_day: e.start.is_date() })
                    .collect(),
            })
            .collect();
        let review = self.syllabus.review.clone();
        CalendarView {
            connection: self.connection.clone(),
            connections: self.connections.clone(),
            ics: self.state.ics_link.clone(),
            home: self.home(&occ),
            persona: self.state.persona,
            day: agenda::day_view(&self.state, &occ, now, self.tz, self.day_offset),
            upcoming: agenda::upcoming(&self.state, &occ, now, 20),
            groups: agenda::groups(&self.state, &occ, now),
            courses,
            reminder: plan.card,
            next_wake_ms: plan.next_wake_ms,
            syllabus: SyllabusView {
                phase: self.syllabus.phase.clone(),
                file_name: self.syllabus.file_name.clone(),
                banner: review.as_ref().map(Review::banner),
                course_color: review.as_ref().map(Review::color),
                can_report: review.as_ref().is_some_and(Review::can_report),
                failure: if let Phase::Failed { failure } = &self.syllabus.phase { Some(failure.view()) } else { None },
                review,
                submit_failed: self.syllabus.submit_failed,
            },
            gate_passed: self.state.gate_passed,
            syncing: self.syncing,
            last_fetched_ms: self.state.last_fetched_ms,
        }
    }

    /// Exécute une commande. `lib` : bibliothèque (dossiers et notes) ; `now` : ms.
    pub fn dispatch<S: LibraryStore + NoteStore>(&mut self, lib: &mut LibraryController<S>, cmd: CalendarCommand, now: i64) -> CalendarReply {
        let r = self.run(lib, cmd, now);
        self.revision += 1;
        r
    }

    fn run<S: LibraryStore + NoteStore>(&mut self, lib: &mut LibraryController<S>, cmd: CalendarCommand, now: i64) -> CalendarReply {
        use CalendarCommand as C;
        match cmd {
            C::SetTimezone { name } => {
                self.tz = nb_calendar::time::resolve_tz(&name).unwrap_or(Tz::UTC);
                CalendarReply::Ok
            }
            C::SetPersona { persona } => {
                self.state.persona = persona;
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::SetServerEnabled { enabled } => {
                self.server_enabled = enabled;
                if enabled {
                    self.refresh(now);
                } else {
                    self.connection = ConnectionState::Disconnected;
                    self.connections.clear();
                }
                CalendarReply::Ok
            }
            C::Refresh => {
                self.refresh(now);
                CalendarReply::Ok
            }
            C::Connect { provider, return_to } => {
                if !self.server_enabled {
                    return err(crate::i18n::t("calendar-error-server-required"));
                }
                self.connection = ConnectionState::Connecting { provider: provider.clone() };
                self.send(api::req::start_connection(&provider, return_to.as_deref()), Purpose::Start { provider });
                CalendarReply::Ok
            }
            C::OAuthReturned { url } => {
                let error = url.split_once('?').map(|(_, q)| q).unwrap_or("").split('&').find_map(|kv| kv.strip_prefix("error=")).map(str::to_string);
                match error {
                    Some(e) => self.connection = ConnectionState::Error { reason: if e == "scope_declined" || e == "no_access" { "scope_declined".into() } else { "other".into() } },
                    None => {
                        self.connection = ConnectionState::Connected;
                        self.state.gate_passed = true;
                        // Un calendrier OAuth remplace le lien ICS.
                        self.drop_ics(&lib.store);
                        self.save(&lib.store);
                    }
                }
                self.refresh(now);
                CalendarReply::Ok
            }
            C::Disconnect { connection_id } => {
                if self.connections.iter().any(|c| c.connection_id == connection_id && c.provider == "microsoft") {
                    self.notices.push(CalendarNotice::MicrosoftRevokeHint);
                }
                self.send(api::req::delete_connection(&connection_id), Purpose::DeleteConnection);
                CalendarReply::Ok
            }
            C::ConnectIcs { url } => {
                let n = match ics::normalize_url(&url) {
                    Ok(n) => n,
                    Err(e) => {
                        self.notices.push(CalendarNotice::IcsError { error: e.clone() });
                        return err(format!("{e:?}"));
                    }
                };
                if self.server_enabled {
                    self.send(api::req::ics_subscribe(&n.url), Purpose::IcsSubscribe { host: n.host });
                } else {
                    let http = HttpRequest { method: "GET".into(), path: n.url.clone(), body: None, content_type: None };
                    self.send(http, Purpose::IcsExternal { url: n.url, host: n.host });
                }
                CalendarReply::Ok
            }
            C::DisconnectIcs => {
                self.drop_ics(&lib.store);
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::SyncNow => {
                if self.server_enabled {
                    self.syncing = true;
                    self.send(api::req::sync_now(), Purpose::Sync);
                } else if let Some(link) = self.state.ics_link.clone() {
                    let http = HttpRequest { method: "GET".into(), path: link.url.clone(), body: None, content_type: None };
                    self.send(http, Purpose::IcsExternal { url: link.url, host: link.host });
                } else {
                    self.notices.push(CalendarNotice::SyncComplete);
                }
                CalendarReply::Ok
            }
            C::ChooseNoCalendar => {
                self.state.has_chosen_no_calendar = true;
                self.state.gate_passed = true;
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::AddManualEvent { form } => {
                let id = crate::types::id_of(new_uuid());
                match self.state.add_manual(&form, self.tz, &id, now) {
                    Ok(e) => {
                        // Serveur configuré : envoi par la file (rejoué après un échec).
                        if self.server_enabled {
                            self.state.manual_outbox.push(ManualOp::Create { uid: e.uid.clone() });
                            self.flush_manual();
                        }
                        self.save(&lib.store);
                        CalendarReply::Created { id: e.uid }
                    }
                    Err(e) => err(format!("{e:?}")),
                }
            }
            C::RemoveEvent { uid } => {
                if self.state.remove_local(&uid) {
                    // Pas encore créé sur le serveur : l'envoi en attente est abandonné ; déjà
                    // créé : suppression envoyée au serveur.
                    self.state.manual_outbox.retain(|op| !matches!(op, ManualOp::Create { uid: u } if *u == uid));
                    if let Some(sid) = self.state.manual_server_ids.remove(&uid) {
                        self.remote.retain(|o| agenda::manual_server_id(o) != Some(sid.as_str()));
                        self.state.manual_outbox.push(ManualOp::Delete { server_id: sid });
                    } else if self.pending.values().any(|p| matches!(p, Purpose::ManualCreate { uid: u } if *u == uid)) {
                        // Création en vol : sa réponse déclenchera la suppression.
                        self.deleted_in_flight.insert(uid.clone());
                    }
                    self.flush_manual();
                    self.save(&lib.store);
                    return CalendarReply::Ok;
                }
                // Événement manuel d'un autre appareil (rendu par le serveur) : `dowze-note:<id>[:…]`,
                // `<id>[:…]` ou l'identifiant seul.
                let id = uid.strip_prefix("dowze-note:").unwrap_or(&uid);
                let id = id.split([':', '@']).next().unwrap_or(id).to_string();
                if self.remote.iter().any(|o| agenda::manual_server_id(o) == Some(id.as_str())) {
                    self.remote.retain(|o| agenda::manual_server_id(o) != Some(id.as_str()));
                    self.state.manual_outbox.push(ManualOp::Delete { server_id: id });
                    self.flush_manual();
                    self.save(&lib.store);
                    CalendarReply::Ok
                } else {
                    err(crate::i18n::t("calendar-error-unknown-event"))
                }
            }
            C::ApplySelection { selection } => {
                agenda::apply_selection(&mut self.state, &selection);
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::SetNotify { group_key, on } => {
                self.state.series_notify.insert(group_key, on);
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::ShowDay { offset } => {
                self.day_offset = offset.clamp(-1, 60);
                CalendarReply::Ok
            }
            C::NewNoteForEvent { event_key } => {
                let Some(o) = self.occurrences(now).into_iter().find(|o| o.event_key == event_key) else { return err(crate::i18n::t("calendar-error-unknown-event")) };
                match self.note_for(lib, &o) {
                    Ok((note_id, created, folder_id, heading)) => CalendarReply::Note { note_id, created, folder_id, action_items_heading: heading },
                    Err(e) => err(e),
                }
            }
            C::AddCourse { name } => {
                let id = format!("course-{}", crate::types::id_of(new_uuid()));
                let name = notes::clean_title(&name);
                let name = if name.is_empty() { crate::i18n::t("calendar-new-course") } else { name };
                self.state.courses.push(Course { id: id.clone(), color: nb_calendar::model::color_for_name(&name), name, meeting_time_line: None, series_key: None, source: SourceKind::Manual, created_ms: now });
                self.state.gate_passed = true;
                self.save(&lib.store);
                CalendarReply::Created { id }
            }
            C::RenameCourse { course_id, name } => {
                let name = notes::clean_title(&name);
                let Some(c) = self.state.courses.iter_mut().find(|c| c.id == course_id) else { return err(crate::i18n::t("calendar-error-unknown-course")) };
                if name.is_empty() {
                    return err(crate::i18n::t("calendar-error-empty-name"));
                }
                c.name = name.clone();
                c.color = nb_calendar::model::color_for_name(&name);
                let color = c.color;
                if let Some(f) = self.state.created_folders.get(&course_id).cloned() {
                    let _ = lib.edit_folder(&f, &name, Some(Color(color)), None);
                }
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::RemoveCourse { course_id } => {
                self.state.courses.retain(|c| c.id != course_id);
                self.state.course_events.retain(|e| e.course_id.as_deref() != Some(course_id.as_str()));
                // Le dossier et ses notes restent dans la bibliothèque.
                self.state.created_folders.remove(&course_id);
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::AddCourseSessions { course_id, class } => {
                let Some(course) = self.state.courses.iter().find(|c| c.id == course_id).cloned() else { return err(crate::i18n::t("calendar-error-unknown-course")) };
                let mut review = Review { course_name: course.name.clone(), meeting_time_line: None, classes: Vec::new(), dates: Vec::new(), today: nb_calendar::time::local_date(now, self.tz), extraction_id: None };
                if let Err(e) = review.upsert_class(None, class) {
                    return err(format!("{e:?}"));
                }
                let uid_base = crate::types::id_of(new_uuid());
                let (_, events) = review.to_calendar(self.tz, &uid_base, now);
                for mut e in events {
                    e.course_id = Some(course_id.clone());
                    self.state.course_events.push(e);
                }
                self.save(&lib.store);
                CalendarReply::Ok
            }
            C::AddExam { course_id, date } => {
                if !self.state.courses.iter().any(|c| c.id == course_id) {
                    return err(crate::i18n::t("calendar-error-unknown-course"));
                }
                let course_name = self.state.courses.iter().find(|c| c.id == course_id).map(|c| c.name.clone()).unwrap_or_default();
                let mut review = Review { course_name, meeting_time_line: None, classes: Vec::new(), dates: Vec::new(), today: nb_calendar::time::local_date(now, self.tz), extraction_id: None };
                let mut d = date;
                d.include = true;
                if let Err(e) = review.upsert_date(None, d) {
                    return err(format!("{e:?}"));
                }
                if review.dates.iter().all(|d| d.past) {
                    return err(crate::i18n::t("calendar-error-past-date"));
                }
                let uid_base = crate::types::id_of(new_uuid());
                let (_, events) = review.to_calendar(self.tz, &uid_base, now);
                let mut created = String::new();
                for mut e in events {
                    e.course_id = Some(course_id.clone());
                    created = e.uid.clone();
                    self.state.course_events.push(e);
                }
                self.save(&lib.store);
                CalendarReply::Created { id: created }
            }
            C::CourseFolder { course_id } => {
                let Some(course) = self.state.courses.iter().find(|c| c.id == course_id).cloned() else { return err(crate::i18n::t("calendar-error-unknown-course")) };
                // Un dossier supprimé par l'utilisateur est oublié puis recréé.
                let first = self.ensure_folder(lib, notes::plan_course_folder(&self.state, &course));
                let r = match first {
                    Err(_) => self.ensure_folder(lib, notes::plan_course_folder(&self.state, &course)),
                    ok => ok,
                };
                match r {
                    Ok(Some(f)) => {
                        self.save(&lib.store);
                        CalendarReply::Created { id: f }
                    }
                    Ok(None) => err(crate::i18n::t("calendar-error-folder-not-created")),
                    Err(e) => err(e),
                }
            }
            C::ReminderTick => {
                // Horloge : nouvel essai des envois en échec.
                self.flush_manual();
                let occ = self.occurrences(now);
                let plan = self.reminders.plan(&self.state, &occ, now);
                self.reminder = plan.card;
                self.next_wake = plan.next_wake_ms;
                CalendarReply::Ok
            }
            C::ReminderDismiss => {
                if let Some(c) = self.reminder.take() {
                    self.reminders.dismiss(&c.event_key, now);
                }
                CalendarReply::Ok
            }
            C::ReminderRecord => {
                let Some(card) = self.reminder.take() else { return err(crate::i18n::t("calendar-error-no-card")) };
                let intent = self.reminders.record(&mut self.state, &card);
                let Some(o) = self.occurrences(now).into_iter().find(|o| o.event_key == card.event_key) else { return err(crate::i18n::t("calendar-error-unknown-event")) };
                match self.note_for(lib, &o) {
                    Ok((note_id, ..)) => CalendarReply::Record { note_id, intent },
                    Err(e) => err(e),
                }
            }
            C::ReminderJoin => {
                let Some(card) = self.reminder.take() else { return err(crate::i18n::t("calendar-error-no-card")) };
                self.reminders.join(&card.event_key);
                CalendarReply::Join { url: card.join_url }
            }
            C::ReminderMute { reason } => {
                if let Some(card) = self.reminder.take() {
                    self.reminders.mute_series(&mut self.state, &card, reason);
                    self.save(&lib.store);
                }
                CalendarReply::Ok
            }
            C::SyllabusStart { source, file_name, bytes } => {
                if let Some(req) = self.syllabus.start(source, &file_name, &bytes, self.tz, now) {
                    if self.server_enabled {
                        let attempt = req.attempt;
                        self.send(api::req::syllabus_extract(&req), Purpose::Syllabus { attempt });
                    } else {
                        self.syllabus.on_failure(req.attempt, Failure::NetworkBlocked);
                    }
                    self.syllabus_req = Some(req);
                }
                CalendarReply::Ok
            }
            C::SyllabusRetry => {
                let Some(mut req) = self.syllabus_req.clone() else { return err(crate::i18n::t("calendar-error-no-file")) };
                match self.syllabus.retry() {
                    Some(attempt) => {
                        req.attempt = attempt;
                        if self.server_enabled {
                            self.send(api::req::syllabus_extract(&req), Purpose::Syllabus { attempt });
                        } else {
                            self.syllabus.on_failure(attempt, Failure::NetworkBlocked);
                        }
                        CalendarReply::Ok
                    }
                    None => err(crate::i18n::t("calendar-error-no-retry")),
                }
            }
            C::SyllabusSetCourseName { name } => {
                if let Some(r) = self.syllabus.review.as_mut() {
                    r.course_name = name;
                }
                CalendarReply::Ok
            }
            C::SyllabusUpsertClass { index, class } => match self.syllabus.review.as_mut().map(|r| r.upsert_class(index, class)) {
                Some(Ok(())) => CalendarReply::Ok,
                Some(Err(e)) => err(format!("{e:?}")),
                None => err(crate::i18n::t("calendar-error-no-review")),
            },
            C::SyllabusUpsertDate { index, date } => match self.syllabus.review.as_mut().map(|r| r.upsert_date(index, date)) {
                Some(Ok(())) => CalendarReply::Ok,
                Some(Err(e)) => err(format!("{e:?}")),
                None => err(crate::i18n::t("calendar-error-no-review")),
            },
            C::SyllabusToggleDate { index } => {
                if let Some(r) = self.syllabus.review.as_mut() {
                    r.toggle_date(index);
                }
                CalendarReply::Ok
            }
            C::SyllabusRemoveClass { index } => {
                if let Some(r) = self.syllabus.review.as_mut() {
                    r.remove_class(index);
                }
                CalendarReply::Ok
            }
            C::SyllabusRemoveDate { index } => {
                if let Some(r) = self.syllabus.review.as_mut() {
                    r.remove_date(index);
                }
                CalendarReply::Ok
            }
            C::SyllabusSubmit => {
                let Some(review) = self.syllabus.submit() else { return err(crate::i18n::t("calendar-error-nothing-to-add")) };
                let uid = crate::types::id_of(new_uuid());
                let (course, events) = review.to_calendar(self.tz, &uid, now);
                let course_id = course.id.clone();
                self.state.courses.push(course.clone());
                self.state.course_events.extend(events);
                self.state.gate_passed = true;
                let folder = self.ensure_folder(lib, notes::plan_course_folder(&self.state, &course));
                self.syllabus.submitted(folder.is_ok());
                if folder.is_ok() {
                    self.syllabus_req = None;
                }
                self.save(&lib.store);
                match folder {
                    Ok(_) => CalendarReply::Created { id: course_id },
                    Err(e) => err(e),
                }
            }
            C::SyllabusClose => {
                if self.syllabus.close() {
                    self.syllabus_req = None;
                    CalendarReply::Ok
                } else {
                    err(crate::i18n::t("calendar-error-adding"))
                }
            }
            C::ServerNotify { json } => {
                let v: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
                if v["type"] == "calendar_changed" {
                    let (from, to) = Self::window(now);
                    self.send(api::req::events(from, to), Purpose::Events);
                    self.flush_manual();
                }
                CalendarReply::Ok
            }
            C::HttpResponse { id, status, body, content_type } => self.on_response(lib, id, status, &body, content_type.as_deref(), now),
        }
    }

    fn drop_ics(&mut self, _store: &dyn LibraryStore) {
        if let Some(link) = self.state.ics_link.take() {
            if let (Some(sub), true) = (link.subscription_id, self.server_enabled) {
                self.send(api::req::ics_unsubscribe(&sub), Purpose::IcsDelete);
            }
        }
        self.state.ics_events.clear();
    }

    fn on_response<S: LibraryStore + NoteStore>(&mut self, lib: &mut LibraryController<S>, id: u64, status: u16, body: &[u8], content_type: Option<&str>, now: i64) -> CalendarReply {
        let Some(purpose) = self.pending.remove(&id) else { return err("réponse inconnue") };
        match purpose {
            Purpose::ManualCreate { uid } => {
                if let Some(sid) = api::req::parse_created(status, body) {
                    self.state.manual_outbox.retain(|op| !matches!(op, ManualOp::Create { uid: u } if *u == uid));
                    let removed = self.deleted_in_flight.remove(&uid) || !self.state.manual_events.iter().any(|e| e.uid == uid);
                    if removed {
                        self.state.manual_outbox.push(ManualOp::Delete { server_id: sid });
                        self.flush_manual();
                    } else {
                        self.state.manual_server_ids.insert(uid, sid);
                    }
                    self.save(&lib.store);
                } else if status != 0 && status < 500 && status != 401 && status != 429 {
                    // Refus définitif (corps invalide) : l'événement reste local.
                    self.state.manual_outbox.retain(|op| !matches!(op, ManualOp::Create { uid: u } if *u == uid));
                    self.deleted_in_flight.remove(&uid);
                    self.save(&lib.store);
                }
                // Échec réseau ou serveur : l'opération reste en file (horloge, relecture).
                return CalendarReply::Ok;
            }
            Purpose::ManualDelete { server_id } => {
                if (200..300).contains(&status) || status == 404 {
                    self.state.manual_outbox.retain(|op| !matches!(op, ManualOp::Delete { server_id: s } if *s == server_id));
                    self.remote.retain(|o| agenda::manual_server_id(o) != Some(server_id.as_str()));
                    self.save(&lib.store);
                }
                return CalendarReply::Ok;
            }
            Purpose::Connections => match api::req::parse_connections(status, body) {
                Ok(c) => {
                    self.connections = c;
                    if !matches!(self.connection, ConnectionState::Connecting { .. }) {
                        self.connection = if self.connections.is_empty() && self.state.ics_link.is_none() { ConnectionState::Disconnected } else { ConnectionState::Connected };
                    }
                    if !self.connections.is_empty() {
                        self.state.gate_passed = true;
                    }
                }
                Err(_) => self.load_failed = true,
            },
            Purpose::IcsList => {
                if let Ok(subs) = api::req::parse_ics_subscriptions(status, body) {
                    // Lien ICS synchronisé entre appareils : adopté s'il n'y en a pas localement.
                    if self.state.ics_link.is_none() {
                        if let Some(s) = subs.first() {
                            self.state.ics_link = Some(IcsLink { url: String::new(), host: s.host.clone(), subscription_id: Some(s.subscription_id.clone()), last_fetched_ms: s.last_fetched_at_ms });
                        }
                    }
                    self.ics_subs = subs;
                }
            }
            Purpose::Events => {
                self.loading = false;
                match api::req::parse_events(status, body) {
                    Ok(ev) => {
                        self.remote = ev;
                        self.reconcile_manual(now);
                        self.load_failed = false;
                        self.state.last_fetched_ms = Some(now);
                        self.save(&lib.store);
                    }
                    // Hors ligne : derniers événements connus.
                    Err(_) => self.load_failed = true,
                }
            }
            Purpose::Start { provider } => match api::req::parse_authorize_url(status, body) {
                Ok(Some(url)) => return CalendarReply::OpenUrl { url },
                Ok(None) => {
                    // Fournisseur sans parcours (démonstration) : connecté tout de suite.
                    let _ = provider;
                    self.connection = ConnectionState::Connected;
                    self.state.gate_passed = true;
                    self.refresh(now);
                }
                Err(_) => {
                    self.connection = ConnectionState::Error { reason: "other".into() };
                    self.notices.push(CalendarNotice::ConnectFailed);
                }
            },
            Purpose::DeleteConnection => {
                if (200..300).contains(&status) {
                    self.state.reset_remote();
                    self.remote.clear();
                    self.save(&lib.store);
                    self.refresh(now);
                } else {
                    self.notices.push(CalendarNotice::DisconnectFailed);
                }
            }
            Purpose::IcsSubscribe { host } => match api::req::parse_ics_subscribe(status, body) {
                Ok(sub) => {
                    // Un lien ICS remplace les connexions OAuth.
                    let ids: Vec<String> = self.connections.iter().map(|c| c.connection_id.clone()).collect();
                    for c in ids {
                        self.send(api::req::delete_connection(&c), Purpose::DeleteConnection);
                    }
                    let old = self.state.ics_link.replace(IcsLink { url: String::new(), host: host.clone(), subscription_id: Some(sub.subscription_id), last_fetched_ms: sub.last_fetched_at_ms });
                    if let Some(old_sub) = old.and_then(|o| o.subscription_id) {
                        self.send(api::req::ics_unsubscribe(&old_sub), Purpose::IcsDelete);
                    }
                    self.state.gate_passed = true;
                    self.connection = ConnectionState::Connected;
                    self.notices.push(CalendarNotice::IcsConnected { host });
                    self.save(&lib.store);
                    self.refresh(now);
                }
                Err(e) => {
                    let error = match e.code.as_str() {
                        "invalid_url" => IcsError::InvalidUrl,
                        "not_a_calendar" => IcsError::NotACalendar,
                        "calendar_too_large" => IcsError::TooLarge,
                        _ => IcsError::FetchFailed { status: Some(e.status) },
                    };
                    self.notices.push(CalendarNotice::IcsError { error });
                }
            },
            Purpose::IcsDelete | Purpose::Link => {}
            Purpose::IcsExternal { url, host } => match ics::check_fetched(status, content_type, body, &[]) {
                Ok(cal) => {
                    self.state.ics_events = cal.events;
                    self.state.ics_link = Some(IcsLink { url, host: host.clone(), subscription_id: None, last_fetched_ms: Some(now) });
                    self.state.gate_passed = true;
                    self.connection = ConnectionState::Connected;
                    self.notices.push(CalendarNotice::IcsConnected { host });
                    self.save(&lib.store);
                }
                Err(error) => self.notices.push(CalendarNotice::IcsError { error }),
            },
            Purpose::Sync => {
                self.syncing = false;
                let ok = (200..300).contains(&status) && serde_json::from_slice::<serde_json::Value>(body).map(|v| v["ok"] != false).unwrap_or(false);
                self.notices.push(if ok { CalendarNotice::SyncComplete } else { CalendarNotice::SyncFailed });
                self.refresh(now);
            }
            Purpose::Syllabus { attempt } => {
                let today = nb_calendar::time::local_date(now, self.tz);
                match api::req::parse_syllabus(status, body) {
                    Ok(r) => {
                        self.syllabus.on_result(attempt, &r, today);
                    }
                    Err(f) => {
                        self.syllabus.on_failure(attempt, f);
                    }
                }
            }
        }
        CalendarReply::Ok
    }

    /// Crée le dossier d'un plan si besoin ; renvoie son identifiant.
    fn ensure_folder<S: LibraryStore + NoteStore>(&mut self, lib: &mut LibraryController<S>, step: FolderStep) -> Result<Option<String>, String> {
        match step {
            FolderStep::None => Ok(None),
            FolderStep::Existing { folder_id } if lib.organizer(&folder_id).is_some() => Ok(Some(folder_id)),
            FolderStep::Existing { folder_id } => {
                // Dossier supprimé par l'utilisateur : recréé.
                notes::forget_folder(&mut self.state, &folder_id);
                Err(crate::i18n::t("calendar-error-folder-deleted"))
            }
            FolderStep::Create { key, title, color } => {
                let f = lib.create_folder(None, OrganizerKind::Folder).map_err(|e| e.to_string())?.ok_or_else(|| crate::i18n::t("calendar-error-folder-not-created"))?;
                lib.edit_folder(&f, &title, color.map(Color), None).map_err(|e| e.to_string())?;
                lib.renaming = None;
                self.state.created_folders.insert(key.clone(), f.clone());
                if self.server_enabled && !key.starts_with("course-") {
                    self.send(api::req::link_series(&key, &f), Purpose::Link);
                }
                Ok(Some(f))
            }
        }
    }

    /// Ouvre ou crée la note d'une occurrence (dossier de série ou de cours créé une fois).
    fn note_for<S: LibraryStore + NoteStore>(&mut self, lib: &mut LibraryController<S>, o: &Occurrence) -> Result<(String, bool, Option<String>, Option<String>), String> {
        let mut plan: NotePlan = notes::plan_note_for_event(&self.state, o, self.tz);
        if let Some(n) = &plan.existing_note {
            if uuid_of(n).and_then(|u| lib.store.note(u).ok().flatten()).is_some_and(|s| s.deleted_at.is_none()) {
                lib.touch_opened(n);
                return Ok((n.clone(), false, None, None));
            }
            notes::forget_note(&mut self.state, &n.clone());
            plan = notes::plan_note_for_event(&self.state, o, self.tz);
        }
        let folder = match self.ensure_folder(lib, plan.folder.clone()) {
            Ok(f) => f,
            Err(_) => {
                plan = notes::plan_note_for_event(&self.state, o, self.tz);
                self.ensure_folder(lib, plan.folder.clone())?
            }
        };
        let previous = std::mem::replace(&mut lib.collection, folder.clone().map(Collection::Folder).unwrap_or(Collection::Unfiled));
        let created = lib.create_note(Some(&plan.title));
        lib.collection = previous;
        let note_id = created.map_err(|e| e.to_string())?;
        notes::commit(&mut self.state, &plan, folder.as_deref(), &note_id);
        if self.server_enabled {
            self.send(api::req::link_event(&o.event_key, &note_id), Purpose::Link);
        }
        self.save(&lib.store);
        Ok((note_id, true, folder, plan.action_items_heading))
    }

    /// Événements locaux (copie), pour l'export ICS d'un cours.
    pub fn export_course_ics(&self, course_id: &str) -> Option<String> {
        let c = self.state.courses.iter().find(|c| c.id == course_id)?;
        let evs: Vec<Event> = self.state.course_events.iter().filter(|e| e.course_id.as_deref() == Some(course_id)).cloned().collect();
        Some(ics::write(&evs, &c.name))
    }

    /// Zone utilisée pour les événements locaux.
    pub fn zone(&self) -> Zone {
        Zone::Named(self.tz.name().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::memory_server;

    const NOW: i64 = 1_794_556_800_000; // ven. 13 nov. 2026 09:00 UTC

    fn setup() -> (crate::store::Server, LibraryController<crate::store::Client>, CalendarController) {
        let srv = memory_server();
        let lib = LibraryController::new(srv.client()).unwrap();
        let mut cal = CalendarController::load(&lib.store);
        cal.tz = nb_calendar::time::resolve_tz("Europe/Paris").unwrap();
        (srv, lib, cal)
    }

    fn respond(cal: &mut CalendarController, lib: &mut LibraryController<crate::store::Client>, path_prefix: &str, status: u16, body: serde_json::Value) -> CalendarReply {
        let reqs = cal.take_requests();
        let r = reqs.iter().find(|r| r.http.path.starts_with(path_prefix)).unwrap_or_else(|| panic!("pas de requête {path_prefix} dans {reqs:?}")).clone();
        let rest: Vec<_> = reqs.into_iter().filter(|x| x.id != r.id).collect();
        cal.outbox.extend(rest);
        cal.dispatch(lib, CalendarCommand::HttpResponse { id: r.id, status, body: serde_json::to_vec(&body).unwrap(), content_type: Some("application/json".into()) }, NOW)
    }

    #[test]
    fn connection_upcoming_and_note_per_event() {
        let (_s, mut lib, mut cal) = setup();
        assert_eq!(cal.view(NOW).home, HomeState::NotConnected);
        cal.dispatch(&mut lib, CalendarCommand::SetServerEnabled { enabled: true }, NOW);
        assert_eq!(cal.view(NOW).home, HomeState::Loading);
        respond(&mut cal, &mut lib, "/v1/calendar/connections", 200, serde_json::json!({ "items": [] }));
        respond(&mut cal, &mut lib, "/v1/calendar/ics-subscriptions", 200, serde_json::json!({ "items": [] }));
        respond(&mut cal, &mut lib, "/v1/calendar/events", 200, serde_json::json!({ "items": [] }));
        assert_eq!(cal.view(NOW).connection, ConnectionState::Disconnected);
        // Connexion Google : URL d'autorisation à ouvrir.
        cal.dispatch(&mut lib, CalendarCommand::Connect { provider: "google".into(), return_to: None }, NOW);
        assert!(matches!(cal.view(NOW).connection, ConnectionState::Connecting { .. }));
        let r = respond(&mut cal, &mut lib, "/v1/calendar/connections/google/start", 200, serde_json::json!({ "authorize_url": "https://accounts.example/auth?x" }));
        assert_eq!(r, CalendarReply::OpenUrl { url: "https://accounts.example/auth?x".into() });
        cal.dispatch(&mut lib, CalendarCommand::OAuthReturned { url: "dowze-note://calendar-connected".into() }, NOW);
        assert_eq!(cal.view(NOW).connection, ConnectionState::Connected);
        respond(&mut cal, &mut lib, "/v1/calendar/connections", 200, serde_json::json!({ "items": [{ "connection_id": "c1", "provider": "google", "account_email": "a@b.c", "health": "healthy" }] }));
        let start = NOW + 10 * 60_000;
        respond(&mut cal, &mut lib, "/v1/calendar/events", 200, serde_json::json!({ "items": [
            { "event_key": "google:c1:m1@1", "series_key": "google:c1:m1", "title": "Chimie", "start_ms": start, "end_ms": start + 3_600_000, "all_day": false, "attendees_count": 0, "my_response": "none", "location": null, "join_url": null, "kind": "course" },
            { "event_key": "google:c1:x", "title": "Revue", "start_ms": NOW + 30_000, "end_ms": NOW + 1_800_000, "all_day": false, "attendees_count": 4, "my_response": "accepted", "location": null, "join_url": "https://meet.google.com/a" }
        ]}));
        let v = cal.view(NOW);
        assert_eq!(v.home, HomeState::Ready);
        assert_eq!(v.upcoming.len(), 2);
        assert_eq!(v.upcoming[0].action, agenda::PrimaryAction::Record);
        assert_eq!(v.upcoming[1].occurrence.kind, EventKind::Course);
        // Carte de rappel : la réunion commence dans 30 s.
        let card = v.reminder.clone().unwrap();
        assert_eq!(card.event_key, "google:c1:x");
        assert_eq!(card.minutes_until_start, 1);
        // « Démarrer une note » : dossier de la série + note datée, une seule fois.
        let r = cal.dispatch(&mut lib, CalendarCommand::NewNoteForEvent { event_key: "google:c1:m1@1".into() }, NOW);
        let CalendarReply::Note { note_id, created: true, folder_id: Some(folder), .. } = r else { panic!("{r:?}") };
        assert_eq!(lib.organizer(&folder).unwrap().title, "Chimie");
        let note = lib.store.note(uuid_of(&note_id).unwrap()).unwrap().unwrap();
        assert_eq!(note.title, "Chimie — 13 nov. 2026");
        assert_eq!(note.organizer, uuid_of(&folder));
        let r = cal.dispatch(&mut lib, CalendarCommand::NewNoteForEvent { event_key: "google:c1:m1@1".into() }, NOW);
        assert!(matches!(r, CalendarReply::Note { created: false, .. }));
        assert_eq!(cal.view(NOW).upcoming[1].action, agenda::PrimaryAction::OpenNote { note_id: note_id.clone() });
        assert!(cal.take_requests().iter().any(|r| r.http.method == "PUT" && r.http.path.starts_with("/v1/calendar/links/events/")));
        // « Enregistrer » depuis la carte : note de réunion non classée + intention.
        let r = cal.dispatch(&mut lib, CalendarCommand::ReminderRecord, NOW);
        let CalendarReply::Record { intent, .. } = r else { panic!("{r:?}") };
        assert!(intent.start_recording);
        assert_eq!(intent.open_url.as_deref(), Some("https://meet.google.com/a"));
        assert!(cal.view(NOW).reminder.is_none());
        // Persistance.
        let again = CalendarController::load(&lib.store);
        assert_eq!(again.state.created_notes.len(), 2);
        assert!(again.state.recording_consent_given);
        assert_eq!(again.state.cached_remote.len(), 2);
    }

    #[test]
    fn courses_exams_and_syllabus() {
        let (_s, mut lib, mut cal) = setup();
        let r = cal.dispatch(&mut lib, CalendarCommand::AddCourse { name: "  Histoire  ".into() }, NOW);
        let CalendarReply::Created { id: course } = r else { panic!() };
        let t = |s| nb_calendar::time::parse_hhmm(s).unwrap();
        cal.dispatch(&mut lib, CalendarCommand::AddCourseSessions { course_id: course.clone(), class: ClassItem { title: "Histoire".into(), weekdays: vec![1, 3], start: t("14:00"), end: t("16:00"), first_date: None, last_date: None, location: None, past: false } }, NOW);
        let date = DateItem { title: "Partiel".into(), kind: EventKind::Exam, date: nb_calendar::time::parse_ymd("2026-11-20").unwrap(), time: Some(t("09:00")), duration_min: None, include: true, past: false };
        assert!(matches!(cal.dispatch(&mut lib, CalendarCommand::AddExam { course_id: course.clone(), date }, NOW), CalendarReply::Created { .. }));
        let v = cal.view(NOW);
        assert_eq!(v.courses[0].course.name, "Histoire");
        assert_eq!(v.courses[0].sessions, ["mar jeu · 14:00–16:00"]);
        assert_eq!(v.courses[0].exams[0].title, "Partiel");
        assert_eq!(v.home, HomeState::Ready);
        // Note de l'examen : dans le dossier du cours.
        let exam = v.upcoming.iter().find(|i| i.occurrence.title == "Partiel").unwrap().occurrence.clone();
        let CalendarReply::Note { folder_id: Some(f), .. } = cal.dispatch(&mut lib, CalendarCommand::NewNoteForEvent { event_key: exam.event_key }, NOW) else { panic!() };
        assert_eq!(cal.view(NOW).courses[0].folder_id.as_deref(), Some(f.as_str()));
        assert!(cal.export_course_ics(&course).unwrap().contains("SUMMARY:Partiel"));

        // Import de syllabus hors ligne : réseau bloqué.
        cal.dispatch(&mut lib, CalendarCommand::SyllabusStart { source: ImportSource::Settings, file_name: "s.pdf".into(), bytes: b"%PDF-1.4".to_vec() }, NOW);
        assert!(matches!(cal.view(NOW).syllabus.phase, Phase::Failed { failure: Failure::NetworkBlocked }));
        // En ligne : extraction, relecture, ajout du cours et de son dossier.
        cal.server_enabled = true;
        cal.dispatch(&mut lib, CalendarCommand::SyllabusStart { source: ImportSource::Settings, file_name: "s.pdf".into(), bytes: b"%PDF-1.4".to_vec() }, NOW);
        respond(&mut cal, &mut lib, syllabus::EXTRACT_PATH, 200, serde_json::json!({
            "extraction_id": "e1", "is_syllabus": true, "course": { "name": "CHIM 101", "meeting_time_line": null },
            "classes": [{ "title": "CM", "weekdays": ["mo"], "start_time": "10:00", "end_time": "11:00", "first_date": null, "last_date": "2026-12-14", "location": null }],
            "events": [{ "title": "Final", "type": "exam", "date": "2026-12-15", "time": null, "duration_seconds": null, "series_id": null }]
        }));
        let v = cal.view(NOW);
        assert_eq!(v.syllabus.phase, Phase::Review);
        assert_eq!(v.syllabus.banner, Some(syllabus::Banner::Review));
        cal.dispatch(&mut lib, CalendarCommand::SyllabusSetCourseName { name: "Chimie 101".into() }, NOW);
        let r = cal.dispatch(&mut lib, CalendarCommand::SyllabusSubmit, NOW);
        assert!(matches!(r, CalendarReply::Created { .. }), "{r:?}");
        let v = cal.view(NOW);
        assert_eq!(v.syllabus.phase, Phase::Idle);
        let chem = v.courses.iter().find(|c| c.course.name == "Chimie 101").unwrap();
        assert!(chem.folder_id.is_some());
        assert_eq!(lib.organizer(chem.folder_id.as_ref().unwrap()).unwrap().title, "Chimie 101");
        // Échec du serveur : plafond horaire.
        cal.dispatch(&mut lib, CalendarCommand::SyllabusStart { source: ImportSource::ManageEvents, file_name: "t.pdf".into(), bytes: b"%PDF-1.4 b".to_vec() }, NOW);
        respond(&mut cal, &mut lib, syllabus::EXTRACT_PATH, 403, serde_json::json!({ "error": { "code": "quota_exceeded", "details": { "resets_at_ms": NOW + 3_600_000 } } }));
        assert_eq!(cal.view(NOW).syllabus.failure.unwrap().retry_at_ms, Some(NOW + 3_600_000));
        // « Réessayer » renvoie la même requête avec la tentative suivante.
        assert!(matches!(cal.dispatch(&mut lib, CalendarCommand::SyllabusRetry, NOW), CalendarReply::Ok));
        let req = cal.take_requests().pop().unwrap();
        let body: serde_json::Value = serde_json::from_slice(req.http.body.as_ref().unwrap()).unwrap();
        assert_eq!(body["attempt"], 4);
        assert!(matches!(cal.view(NOW).syllabus.phase, Phase::Parsing { attempt: 4 }));
    }

    #[test]
    fn manual_events_go_through_the_server_and_never_show_twice() {
        let (_s, mut lib, mut cal) = setup();
        cal.dispatch(&mut lib, CalendarCommand::SetServerEnabled { enabled: true }, NOW);
        respond(&mut cal, &mut lib, "/v1/calendar/connections", 200, serde_json::json!({ "items": [] }));
        respond(&mut cal, &mut lib, "/v1/calendar/ics", 200, serde_json::json!({ "items": [] }));
        respond(&mut cal, &mut lib, "/v1/calendar/events", 200, serde_json::json!({ "items": [] }));
        let tomorrow = nb_calendar::time::local_date(NOW + 86_400_000, cal.tz);
        let form = ManualEventForm { name: "Oral d'anglais".into(), date: Some(tomorrow), time: nb_calendar::time::parse_hhmm("10:00"), ..Default::default() };
        let CalendarReply::Created { id: uid } = cal.dispatch(&mut lib, CalendarCommand::AddManualEvent { form }, NOW) else { panic!() };
        let count = |cal: &CalendarController| cal.occurrences(NOW).iter().filter(|o| o.title == "Oral d'anglais").count();
        // Premier envoi en échec réseau : l'opération reste en file, l'événement local s'affiche.
        let reqs = cal.take_requests();
        let post = reqs.iter().find(|r| r.http.method == "POST" && r.http.path == "/v1/calendar/manual-events").expect("envoi au serveur").clone();
        let body: serde_json::Value = serde_json::from_slice(post.http.body.as_ref().unwrap()).unwrap();
        assert_eq!((body["title"].as_str(), body["recurrence"].is_null()), (Some("Oral d'anglais"), true));
        assert_eq!(body["tzid"], "Europe/Paris", "fuseau propre de l'événement envoyé au serveur");
        let start = body["start_ms"].as_i64().unwrap();
        cal.dispatch(&mut lib, CalendarCommand::HttpResponse { id: post.id, status: 0, body: vec![], content_type: None }, NOW);
        assert_eq!(cal.state.manual_outbox.len(), 1);
        assert_eq!(count(&cal), 1);
        // Nouvel essai à l'horloge, accepté : l'identifiant du serveur est retenu (persisté).
        cal.dispatch(&mut lib, CalendarCommand::ReminderTick, NOW);
        respond(&mut cal, &mut lib, "/v1/calendar/manual-events", 201, serde_json::json!({ "event_id": "srv-1" }));
        assert!(cal.state.manual_outbox.is_empty());
        assert_eq!(CalendarController::load(&lib.store).state.manual_server_ids.get(&uid).map(String::as_str), Some("srv-1"));
        // Le serveur rend le même événement : une seule occurrence.
        let occ = |id: &str, title: &str| serde_json::json!({ "event_key": format!("dowze-note:{id}:{start}"), "title": title, "start_ms": start, "end_ms": start + 3_600_000, "source": "manual" });
        cal.dispatch(&mut lib, CalendarCommand::ServerNotify { json: r#"{"type":"calendar_changed","seq":1}"#.into() }, NOW);
        respond(&mut cal, &mut lib, "/v1/calendar/events", 200, serde_json::json!({ "items": [occ("srv-1", "Oral d'anglais"), occ("srv-2", "Club photo")] }));
        assert_eq!(count(&cal), 1, "jamais deux fois");
        assert!(cal.occurrences(NOW).iter().any(|o| o.title == "Club photo"), "événement d'un autre appareil");
        // Suppression locale → DELETE au serveur ; l'occurrence distante disparaît aussi.
        assert_eq!(cal.dispatch(&mut lib, CalendarCommand::RemoveEvent { uid: uid.clone() }, NOW), CalendarReply::Ok);
        assert_eq!(count(&cal), 0);
        respond(&mut cal, &mut lib, "/v1/calendar/manual-events/srv-1", 204, serde_json::Value::Null);
        assert!(cal.state.manual_outbox.is_empty() && cal.state.manual_server_ids.is_empty());
        // Événement d'un autre appareil, désigné comme le fait la coquille de bureau.
        cal.dispatch(&mut lib, CalendarCommand::RemoveEvent { uid: format!("srv-2@{start}") }, NOW);
        assert!(!cal.occurrences(NOW).iter().any(|o| o.title == "Club photo"));
        respond(&mut cal, &mut lib, "/v1/calendar/manual-events/srv-2", 204, serde_json::Value::Null);
        // Supprimé sur un autre appareil : la copie locale disparaît à la relecture.
        let form = ManualEventForm { name: "Permanence".into(), date: Some(tomorrow), time: nb_calendar::time::parse_hhmm("14:00"), ..Default::default() };
        cal.dispatch(&mut lib, CalendarCommand::AddManualEvent { form }, NOW);
        respond(&mut cal, &mut lib, "/v1/calendar/manual-events", 201, serde_json::json!({ "event_id": "srv-3" }));
        cal.dispatch(&mut lib, CalendarCommand::Refresh, NOW);
        respond(&mut cal, &mut lib, "/v1/calendar/events", 200, serde_json::json!({ "items": [] }));
        assert!(!cal.occurrences(NOW).iter().any(|o| o.title == "Permanence"));

        // Sans serveur configuré : local seulement, aucune requête.
        let (_s2, mut lib2, mut local) = setup();
        let form = ManualEventForm { name: "Hors ligne".into(), date: Some(tomorrow), time: nb_calendar::time::parse_hhmm("09:00"), ..Default::default() };
        local.dispatch(&mut lib2, CalendarCommand::AddManualEvent { form }, NOW);
        assert!(local.take_requests().is_empty() && local.state.manual_outbox.is_empty());
        assert_eq!(local.occurrences(NOW).iter().filter(|o| o.title == "Hors ligne").count(), 1);
    }

    #[test]
    fn manual_events_ics_and_gate() {
        let (_s, mut lib, mut cal) = setup();
        cal.dispatch(&mut lib, CalendarCommand::ChooseNoCalendar, NOW);
        assert_eq!(cal.view(NOW).home, HomeState::NoCalendar);
        let form = ManualEventForm { name: "Réunion d'équipe".into(), repeats: true, days: vec![0, 2], time: nb_calendar::time::parse_hhmm("10:00"), ..Default::default() };
        let CalendarReply::Created { id } = cal.dispatch(&mut lib, CalendarCommand::AddManualEvent { form }, NOW) else { panic!() };
        assert!(id.starts_with("manual-"));
        let v = cal.view(NOW);
        assert!(v.gate_passed);
        assert_eq!(v.groups.len(), 1);
        assert!(v.groups[0].added_by_you);
        cal.dispatch(&mut lib, CalendarCommand::ApplySelection { selection: vec![(v.groups[0].group_key.clone(), false)] }, NOW);
        assert!(cal.view(NOW).upcoming.is_empty());
        // Lien ICS lu par le client (sans serveur).
        assert!(matches!(cal.dispatch(&mut lib, CalendarCommand::ConnectIcs { url: "ftp://x".into() }, NOW), CalendarReply::Error { .. }));
        assert!(matches!(cal.take_notices()[0], CalendarNotice::IcsError { error: IcsError::InvalidUrl }));
        cal.dispatch(&mut lib, CalendarCommand::ConnectIcs { url: "webcal://lms.example.edu/feed.ics".into() }, NOW);
        let req = cal.take_requests().pop().unwrap();
        assert!(req.external);
        assert_eq!(req.http.path, "https://lms.example.edu/feed.ics");
        let body = b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Examen de maths\r\nDTSTART:20261116T090000Z\r\nDTEND:20261116T110000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n".to_vec();
        cal.dispatch(&mut lib, CalendarCommand::HttpResponse { id: req.id, status: 200, body, content_type: Some("text/calendar".into()) }, NOW);
        assert_eq!(cal.take_notices(), [CalendarNotice::IcsConnected { host: "lms.example.edu".into() }]);
        let v = cal.view(NOW);
        assert_eq!(v.ics.as_ref().unwrap().host, "lms.example.edu");
        assert!(v.upcoming.iter().any(|i| i.occurrence.title == "Examen de maths" && i.occurrence.kind == EventKind::Exam));
        cal.dispatch(&mut lib, CalendarCommand::DisconnectIcs, NOW);
        assert!(cal.view(NOW).ics.is_none());
    }
}

//! Import de syllabus par IA (écran 50, tranche `syllabusImport` d'etats-ui §5.2).
//!
//! * Requête `POST /v1/calendar/syllabus/extract` ([`ExtractRequest`]) : PDF en base64 (14 Mo au
//!   plus) ou texte déjà extrait, fuseau et date du jour (pour les années implicites).
//! * Réponse [`ExtractResult`] : `course {name, meeting_time_line}`, séances récurrentes
//!   (`classes`) et dates (`events`, type `exam | deadline | class_meeting | other`, comme le
//!   modèle de résultat de l'écran 50 §4.4).
//! * Échecs ([`Failure`]) : codes serveur → écran (titre, bouton, « Signaler »).
//! * Machine à états ([`SyllabusImport`]) : `idle → parsing(n) → review | failed`, réponse d'une
//!   tentative périmée ignorée, « Réessayer » (n + 1) qui réutilise l'extraction serveur.
//! * Relecture ([`Review`]) : nom du cours (couleur dérivée), séances, dates à inclure, dates
//!   passées exclues, bannières, sous-formulaires validés.
//! * [`Review::to_calendar`] : un [`Course`] et ses [`Event`] (séances hebdomadaires, examens,
//!   échéances) à ajouter au calendrier Dowze Note ; le dossier du cours vient de
//!   [`crate::notes::plan_course_folder`].

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, NaiveTime, Weekday};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::model::{color_for_name, Course, Event, EventKind, EventTime, SourceKind};
use crate::rrule::{RRule, Until};
use crate::time::{hhmm, local_date, parse_hhmm, parse_ymd, short_date, weekday_short, Zone};

/// Taille maximale d'un PDF (« 14 MB »).
pub const MAX_PDF_BYTES: usize = 14 * 1024 * 1024;
/// Libellé de la limite.
pub const MAX_PDF_LABEL: &str = "14 MB";
/// Route serveur.
pub const EXTRACT_PATH: &str = "/v1/calendar/syllabus/extract";
/// Durée d'un semestre quand la dernière séance n'est pas connue (semaines).
pub const DEFAULT_TERM_WEEKS: i64 = 15;

/// Point d'entrée (`importSource`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportSource {
    Settings,
    ManageEvents,
    HomeEmptyState,
    OnboardingGate,
    HomeCard,
}

/// Corps de `POST /v1/calendar/syllabus/extract`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractRequest {
    /// PDF en base64 (sans saut de ligne).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pdf_base64: Option<String>,
    /// Texte extrait par le client (repli, ou documents non PDF).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub filename: Option<String>,
    /// Fuseau IANA de l'utilisateur.
    pub timezone: String,
    /// Date du jour (`AAAA-MM-JJ`) : année des dates sans année.
    pub today: String,
    /// Tentative (1, 2…).
    pub attempt: u32,
}

/// Cours extrait.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractCourse {
    pub name: String,
    #[serde(default)]
    pub meeting_time_line: Option<String>,
}

/// Séance récurrente extraite.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractClass {
    pub title: String,
    /// `mo`, `tu`… (ou noms complets en anglais / français, tolérés).
    pub weekdays: Vec<String>,
    pub start_time: String,
    pub end_time: String,
    #[serde(default)]
    pub first_date: Option<String>,
    #[serde(default)]
    pub last_date: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
}

/// Type d'une date extraite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractKind {
    Exam,
    Deadline,
    ClassMeeting,
    Other,
}

/// Date extraite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractEvent {
    pub title: String,
    #[serde(rename = "type")]
    pub kind: ExtractKind,
    /// `AAAA-MM-JJ`.
    pub date: String,
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub duration_seconds: Option<u32>,
    #[serde(default)]
    pub series_id: Option<String>,
}

/// Réponse du serveur.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractResult {
    #[serde(default)]
    pub extraction_id: Option<String>,
    #[serde(default = "yes")]
    pub is_syllabus: bool,
    #[serde(default)]
    pub course: ExtractCourse,
    #[serde(default)]
    pub classes: Vec<ExtractClass>,
    #[serde(default)]
    pub events: Vec<ExtractEvent>,
}

fn yes() -> bool {
    true
}

/// Famille d'échec (écran 50 §4.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Failure {
    NotASyllabus,
    InvalidPdf,
    PdfTooLarge { limit: String },
    /// Bouton grisé jusqu'à `retry_at_ms` (réveil automatique).
    RateLimited { retry_at_ms: Option<i64> },
    /// Fermer, sans « Signaler ».
    FeatureDisabled,
    ServerBusy,
    /// Réseau bloqué (pas de réponse du serveur).
    NetworkBlocked,
    /// Autre (`syllabusSomethingWentWrongBody`).
    Other { code: String },
}

/// Présentation d'un échec.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailureView {
    /// Clé de titre (absent pour le réseau bloqué).
    pub title_key: Option<&'static str>,
    pub body_key: &'static str,
    /// Bouton principal : `retry`, `import_anyway` ou `close`.
    pub primary: &'static str,
    pub can_report: bool,
    pub retry_at_ms: Option<i64>,
}

impl Failure {
    /// Réessayable (sinon « Importer quand même »).
    pub fn retryable(&self) -> bool {
        matches!(self, Failure::RateLimited { .. } | Failure::ServerBusy | Failure::NetworkBlocked | Failure::Other { .. })
    }

    /// Vue de l'écran d'échec.
    pub fn view(&self) -> FailureView {
        let (title_key, body_key) = match self {
            Failure::NotASyllabus => (Some("syllabus-not-syllabus-title"), "syllabus-not-syllabus-body"),
            Failure::InvalidPdf => (Some("syllabus-invalid-pdf-title"), "syllabus-invalid-pdf-body"),
            Failure::PdfTooLarge { .. } => (Some("syllabus-too-large-title"), "syllabus-too-large-body"),
            Failure::RateLimited { .. } => (Some("syllabus-rate-limited-title"), "syllabus-rate-limited-body"),
            Failure::FeatureDisabled => (Some("syllabus-unavailable-title"), "syllabus-unavailable-body"),
            Failure::ServerBusy => (Some("syllabus-busy-title"), "syllabus-busy-body"),
            Failure::NetworkBlocked => (None, "syllabus-network-blocked"),
            Failure::Other { .. } => (None, "syllabus-generic-error"),
        };
        let primary = match self {
            Failure::FeatureDisabled => "close",
            f if f.retryable() => "retry",
            _ => "import_anyway",
        };
        FailureView {
            title_key,
            body_key,
            primary,
            can_report: !matches!(self, Failure::FeatureDisabled),
            retry_at_ms: if let Failure::RateLimited { retry_at_ms } = self { *retry_at_ms } else { None },
        }
    }

    /// Depuis une réponse d'erreur du serveur (`{error: {code, details}}`, api-serveur §1.4).
    /// `status = 0` : pas de réponse (réseau).
    pub fn from_response(status: u16, body: &[u8]) -> Failure {
        if status == 0 {
            return Failure::NetworkBlocked;
        }
        let v: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
        let code = v["error"]["code"].as_str().unwrap_or("").to_string();
        let details = &v["error"]["details"];
        match code.as_str() {
            "not_a_syllabus" => Failure::NotASyllabus,
            "invalid_pdf" | "unsupported_content_type" => Failure::InvalidPdf,
            "pdf_too_large" | "asset_too_large" => Failure::PdfTooLarge { limit: MAX_PDF_LABEL.into() },
            "quota_exceeded" | "rate_limited" => {
                let at = details["resets_at_ms"].as_i64().or_else(|| v["error"]["retry_after_ms"].as_i64().map(|ms| -ms));
                Failure::RateLimited { retry_at_ms: at.filter(|x| *x > 0) }
            }
            "ai_disabled" | "capability_required" | "blocked_by_org" => Failure::FeatureDisabled,
            "server_busy" | "unavailable" => Failure::ServerBusy,
            _ if status == 413 => Failure::PdfTooLarge { limit: MAX_PDF_LABEL.into() },
            _ if status == 429 => Failure::RateLimited { retry_at_ms: None },
            _ if status == 503 => Failure::ServerBusy,
            "" => Failure::Other { code: format!("http_{status}") },
            _ => Failure::Other { code },
        }
    }
}

// ------------------------------------------------------------------------- base64

/// Base64 standard (RFC 4648, avec remplissage), sans saut de ligne.
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

// ------------------------------------------------------------------------- relecture

/// Séance (ligne « CHIM 101 · lun, mer · 10:00–11:15 »).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassItem {
    pub title: String,
    /// 0 = lundi.
    pub weekdays: Vec<u32>,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub first_date: Option<NaiveDate>,
    pub last_date: Option<NaiveDate>,
    pub location: Option<String>,
    /// Toutes les séances sont passées.
    pub past: bool,
}

impl ClassItem {
    /// « lun, mer · 10:00–11:15 ».
    pub fn schedule_label(&self) -> String {
        let days: Vec<String> = self.weekdays.iter().map(|d| weekday_short(weekday_of(*d))).collect();
        format!("{} · {}–{}", days.join(", "), hhmm(self.start), hhmm(self.end))
    }
}

/// Date importante (ligne avec case ronde « inclure »).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateItem {
    pub title: String,
    pub kind: EventKind,
    pub date: NaiveDate,
    pub time: Option<NaiveTime>,
    pub duration_min: Option<u32>,
    pub include: bool,
    pub past: bool,
}

impl DateItem {
    /// « 12 oct. ».
    pub fn date_label(&self) -> String {
        short_date(self.date)
    }
}

/// Bannière de relecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Banner {
    /// `syllabusReviewBanner`.
    Review,
    /// `syllabusReviewBannerAllPast`.
    AllPast,
    /// `syllabusReviewBannerNoDates`.
    NoDates,
}

/// Erreur d'un sous-formulaire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormError {
    /// `syllabusFormSaveHint`.
    MissingFields,
    /// `syllabusEndTimeBeforeStart`.
    EndBeforeStart,
}

/// Relecture modifiable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    pub course_name: String,
    pub meeting_time_line: Option<String>,
    pub classes: Vec<ClassItem>,
    pub dates: Vec<DateItem>,
    pub today: NaiveDate,
    pub extraction_id: Option<String>,
}

fn weekday_of(i: u32) -> Weekday {
    [Weekday::Mon, Weekday::Tue, Weekday::Wed, Weekday::Thu, Weekday::Fri, Weekday::Sat, Weekday::Sun][(i % 7) as usize]
}

/// Lit un jour (`mo`, `monday`, `lundi`, `lun`, `1`…) ; 0 = lundi.
pub fn parse_weekday(s: &str) -> Option<u32> {
    let s = s.trim().to_lowercase();
    const NAMES: [&[&str]; 7] = [
        &["mo", "mon", "monday", "lun", "lundi", "m"],
        &["tu", "tue", "tues", "tuesday", "mar", "mardi", "t"],
        &["we", "wed", "wednesday", "mer", "mercredi", "w"],
        &["th", "thu", "thur", "thurs", "thursday", "jeu", "jeudi", "r"],
        &["fr", "fri", "friday", "ven", "vendredi", "f"],
        &["sa", "sat", "saturday", "sam", "samedi"],
        &["su", "sun", "sunday", "dim", "dimanche"],
    ];
    NAMES.iter().position(|n| n.contains(&s.trim_end_matches('.'))).map(|i| i as u32)
}

fn kind_of(k: ExtractKind) -> EventKind {
    match k {
        ExtractKind::Exam => EventKind::Exam,
        ExtractKind::Deadline => EventKind::Deadline,
        ExtractKind::ClassMeeting => EventKind::Course,
        ExtractKind::Other => EventKind::Other,
    }
}

impl Review {
    /// Relecture depuis la réponse : les `class_meeting` datées sont regroupées (par `series_id`,
    /// sinon par titre) en séances hebdomadaires ; les dates passées sont exclues.
    pub fn from_result(r: &ExtractResult, today: NaiveDate) -> Review {
        let mut classes: Vec<ClassItem> = r
            .classes
            .iter()
            .filter_map(|c| {
                let mut days: Vec<u32> = c.weekdays.iter().filter_map(|d| parse_weekday(d)).collect();
                days.sort();
                days.dedup();
                let start = parse_hhmm(&c.start_time)?;
                let end = parse_hhmm(&c.end_time).filter(|e| *e > start).unwrap_or(start + Duration::minutes(60));
                (!days.is_empty()).then(|| ClassItem {
                    title: c.title.trim().to_string(),
                    weekdays: days,
                    start,
                    end,
                    first_date: c.first_date.as_deref().and_then(parse_ymd),
                    last_date: c.last_date.as_deref().and_then(parse_ymd),
                    location: c.location.clone().filter(|l| !l.trim().is_empty()),
                    past: false,
                })
            })
            .collect();
        // Séances datées : regroupement.
        let mut series: BTreeMap<String, Vec<&ExtractEvent>> = BTreeMap::new();
        for e in r.events.iter().filter(|e| e.kind == ExtractKind::ClassMeeting) {
            series.entry(e.series_id.clone().unwrap_or_else(|| e.title.trim().to_lowercase())).or_default().push(e);
        }
        for (_, evs) in series {
            let dated: Vec<(NaiveDate, Option<NaiveTime>, Option<u32>)> = evs.iter().filter_map(|e| Some((parse_ymd(&e.date)?, e.time.as_deref().and_then(parse_hhmm), e.duration_seconds))).collect();
            let Some(first) = dated.iter().map(|d| d.0).min() else { continue };
            let last = dated.iter().map(|d| d.0).max();
            let mut days: Vec<u32> = dated.iter().map(|d| d.0.weekday().num_days_from_monday()).collect();
            days.sort();
            days.dedup();
            let start = dated.iter().find_map(|d| d.1).unwrap_or(NaiveTime::from_hms_opt(9, 0, 0).unwrap_or(NaiveTime::MIN));
            let dur = dated.iter().find_map(|d| d.2).unwrap_or(3600);
            classes.push(ClassItem { title: evs[0].title.trim().to_string(), weekdays: days, start, end: start + Duration::seconds(i64::from(dur)), first_date: Some(first), last_date: last, location: None, past: false });
        }
        let dates = r
            .events
            .iter()
            .filter(|e| e.kind != ExtractKind::ClassMeeting)
            .filter_map(|e| {
                let date = parse_ymd(&e.date)?;
                Some(DateItem {
                    title: e.title.trim().to_string(),
                    kind: kind_of(e.kind),
                    date,
                    time: e.time.as_deref().and_then(parse_hhmm),
                    duration_min: e.duration_seconds.map(|s| s.div_ceil(60)),
                    include: date >= today,
                    past: date < today,
                })
            })
            .collect();
        let mut rv = Review { course_name: r.course.name.trim().to_string(), meeting_time_line: r.course.meeting_time_line.clone(), classes, dates, today, extraction_id: r.extraction_id.clone() };
        rv.refresh_past();
        rv.dates.sort_by_key(|d| (d.date, d.time));
        rv
    }

    fn refresh_past(&mut self) {
        let today = self.today;
        for c in &mut self.classes {
            c.past = c.last_date.is_some_and(|l| l < today);
        }
        for d in &mut self.dates {
            d.past = d.date < today;
            if d.past {
                d.include = false;
            }
        }
    }

    /// Nom effectif (« Nouveau cours » si vide).
    pub fn effective_name(&self) -> String {
        let n = self.course_name.trim();
        if n.is_empty() {
            nb_i18n::tr("calendar-new-course")
        } else {
            n.to_string()
        }
    }

    /// Couleur de la pastille (dérivée du nom).
    pub fn color(&self) -> u32 {
        color_for_name(&self.effective_name())
    }

    /// Bannière.
    pub fn banner(&self) -> Banner {
        if self.classes.is_empty() && self.dates.is_empty() {
            Banner::NoDates
        } else if self.classes.iter().all(|c| c.past) && self.dates.iter().all(|d| d.past) {
            Banner::AllPast
        } else {
            Banner::Review
        }
    }

    /// « Signaler un problème » : seulement si rien n'a été extrait.
    pub fn can_report(&self) -> bool {
        self.classes.is_empty() && self.dates.is_empty()
    }

    /// Ajoute (`index = None`) ou modifie une séance.
    pub fn upsert_class(&mut self, index: Option<usize>, mut c: ClassItem) -> Result<(), FormError> {
        if c.title.trim().is_empty() || c.weekdays.is_empty() {
            return Err(FormError::MissingFields);
        }
        if c.end <= c.start {
            return Err(FormError::EndBeforeStart);
        }
        c.past = c.last_date.is_some_and(|l| l < self.today);
        match index.and_then(|i| self.classes.get_mut(i)) {
            Some(slot) => *slot = c,
            None => self.classes.push(c),
        }
        Ok(())
    }

    /// Ajoute (`index = None`) ou modifie une date.
    pub fn upsert_date(&mut self, index: Option<usize>, mut d: DateItem) -> Result<(), FormError> {
        if d.title.trim().is_empty() {
            return Err(FormError::MissingFields);
        }
        d.past = d.date < self.today;
        d.include = d.include && !d.past;
        match index.and_then(|i| self.dates.get_mut(i)) {
            Some(slot) => *slot = d,
            None => self.dates.push(d),
        }
        self.dates.sort_by_key(|d| (d.date, d.time));
        Ok(())
    }

    /// Bascule la case « inclure » (sans effet sur une date passée).
    pub fn toggle_date(&mut self, i: usize) {
        if let Some(d) = self.dates.get_mut(i) {
            if !d.past {
                d.include = !d.include;
            }
        }
    }

    /// Supprime une séance ou une date.
    pub fn remove_class(&mut self, i: usize) {
        if i < self.classes.len() {
            self.classes.remove(i);
        }
    }

    /// Supprime une date.
    pub fn remove_date(&mut self, i: usize) {
        if i < self.dates.len() {
            self.dates.remove(i);
        }
    }

    /// « Ajouter le cours » : cours et événements (séances non terminées, dates incluses et à
    /// venir). `id` : identifiant unique du cours ; `now` : ms.
    pub fn to_calendar(&self, tz: Tz, id: &str, now: i64) -> (Course, Vec<Event>) {
        let course_id = format!("course-{id}");
        let course = Course {
            id: course_id.clone(),
            name: self.effective_name(),
            color: self.color(),
            meeting_time_line: self.meeting_time_line.clone(),
            series_key: None,
            source: SourceKind::Syllabus,
            created_ms: now,
        };
        let today = local_date(now, tz).max(self.today);
        let zone = Zone::Named(tz.name().to_string());
        let mut events = Vec::new();
        for (i, c) in self.classes.iter().enumerate().filter(|(_, c)| !c.past) {
            let from = c.first_date.unwrap_or(today);
            // Première date ≥ début qui tombe un jour choisi.
            let Some(first) = (0..7).map(|k| from + Duration::days(k)).find(|d| c.weekdays.contains(&d.weekday().num_days_from_monday())) else { continue };
            let last = c.last_date.unwrap_or(first + Duration::weeks(DEFAULT_TERM_WEEKS));
            let mut rule = RRule::weekly(&c.weekdays.iter().map(|d| weekday_of(*d)).collect::<Vec<_>>());
            rule.until = Some(Until::Date(last));
            let title = if c.title.trim().is_empty() { course.name.clone() } else { c.title.trim().to_string() };
            let mut e = Event::new(
                SourceKind::Syllabus,
                format!("syllabus-{id}-c{i}"),
                title,
                EventTime::DateTime { local: first.and_time(c.start), zone: zone.clone() },
                Some(EventTime::DateTime { local: first.and_time(c.end), zone: zone.clone() }),
            );
            e.rrule = Some(rule);
            e.location = c.location.clone();
            e.kind = Some(EventKind::Course);
            e.course_id = Some(course_id.clone());
            events.push(e);
        }
        for (i, d) in self.dates.iter().enumerate().filter(|(_, d)| d.include && !d.past) {
            let (start, end) = match d.time {
                Some(t) => {
                    let dur = Duration::minutes(i64::from(d.duration_min.unwrap_or(if d.kind == EventKind::Exam { 120 } else { 60 })));
                    (EventTime::DateTime { local: d.date.and_time(t), zone: zone.clone() }, Some(EventTime::DateTime { local: d.date.and_time(t) + dur, zone: zone.clone() }))
                }
                None => (EventTime::Date { date: d.date }, Some(EventTime::Date { date: d.date + Duration::days(1) })),
            };
            let mut e = Event::new(SourceKind::Syllabus, format!("syllabus-{id}-d{i}"), d.title.trim(), start, end);
            e.kind = Some(d.kind);
            e.course_id = Some(course_id.clone());
            events.push(e);
        }
        (course, events)
    }
}

// ------------------------------------------------------------------------- machine à états

/// Phase de l'import.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "phase", rename_all = "snake_case")]
pub enum Phase {
    Idle,
    /// « Analyse de votre syllabus… ».
    Parsing { attempt: u32 },
    Review,
    Failed { failure: Failure },
    /// « Ajouter le cours » en cours.
    Submitting,
}

/// Import en cours (tranche `syllabusImport`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyllabusImport {
    pub phase: Phase,
    pub source: Option<ImportSource>,
    pub file_name: Option<String>,
    pub attempt: u32,
    pub review: Option<Review>,
    /// Échec de « Ajouter le cours » (alerte au-dessus du bouton).
    pub submit_failed: bool,
}

impl Default for SyllabusImport {
    fn default() -> Self {
        SyllabusImport { phase: Phase::Idle, source: None, file_name: None, attempt: 0, review: None, submit_failed: false }
    }
}

impl SyllabusImport {
    /// Fichier choisi : renvoie la requête à envoyer, ou passe en échec (trop gros, pas un PDF).
    pub fn start(&mut self, source: ImportSource, file_name: &str, bytes: &[u8], tz: Tz, now: i64) -> Option<ExtractRequest> {
        self.source = Some(source);
        self.file_name = Some(file_name.to_string());
        self.review = None;
        self.submit_failed = false;
        self.attempt += 1;
        if bytes.len() > MAX_PDF_BYTES {
            self.phase = Phase::Failed { failure: Failure::PdfTooLarge { limit: MAX_PDF_LABEL.into() } };
            return None;
        }
        if !bytes.starts_with(b"%PDF") {
            self.phase = Phase::Failed { failure: Failure::InvalidPdf };
            return None;
        }
        self.phase = Phase::Parsing { attempt: self.attempt };
        Some(ExtractRequest {
            pdf_base64: Some(base64(bytes)),
            text: None,
            filename: Some(file_name.to_string()),
            timezone: tz.name().to_string(),
            today: local_date(now, tz).format("%Y-%m-%d").to_string(),
            attempt: self.attempt,
        })
    }

    /// Nouvel essai après un échec réessayable (`parsing(n + 1)`) : renvoie la tentative.
    pub fn retry(&mut self) -> Option<u32> {
        match &self.phase {
            Phase::Failed { failure } if failure.retryable() => {
                self.attempt += 1;
                self.phase = Phase::Parsing { attempt: self.attempt };
                Some(self.attempt)
            }
            _ => None,
        }
    }

    /// Réponse du serveur pour la tentative `attempt` (périmée → ignorée, renvoie faux).
    pub fn on_result(&mut self, attempt: u32, r: &ExtractResult, today: NaiveDate) -> bool {
        if self.phase != (Phase::Parsing { attempt }) {
            return false;
        }
        if !r.is_syllabus {
            self.phase = Phase::Failed { failure: Failure::NotASyllabus };
            return true;
        }
        self.review = Some(Review::from_result(r, today));
        self.phase = Phase::Review;
        true
    }

    /// Échec pour la tentative `attempt` (périmée → ignorée).
    pub fn on_failure(&mut self, attempt: u32, f: Failure) -> bool {
        if self.phase != (Phase::Parsing { attempt }) {
            return false;
        }
        self.phase = Phase::Failed { failure: f };
        true
    }

    /// « Ajouter le cours » : passe en envoi et renvoie la relecture.
    pub fn submit(&mut self) -> Option<Review> {
        if self.phase != Phase::Review {
            return None;
        }
        self.phase = Phase::Submitting;
        self.submit_failed = false;
        self.review.clone()
    }

    /// Résultat de l'ajout.
    pub fn submitted(&mut self, ok: bool) {
        if ok {
            *self = SyllabusImport { attempt: self.attempt, ..Default::default() };
        } else {
            self.phase = Phase::Review;
            self.submit_failed = true;
        }
    }

    /// Fermeture / abandon (une réponse tardive sera ignorée).
    pub fn close(&mut self) -> bool {
        if self.phase == Phase::Submitting {
            return false;
        }
        *self = SyllabusImport { attempt: self.attempt, ..Default::default() };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Persona;
    use chrono_tz::Europe::Paris;

    fn result() -> ExtractResult {
        serde_json::from_value(serde_json::json!({
            "extraction_id": "x1", "is_syllabus": true,
            "course": {"name": "CHIM 101", "meeting_time_line": "Lun/Mer 10:00-11:15"},
            "classes": [{"title": "CHIM 101", "weekdays": ["mo", "Wednesday"], "start_time": "10:00", "end_time": "11:15", "first_date": "2026-09-07", "last_date": "2026-12-16", "location": "Amphi A"}],
            "events": [
                {"title": "Partiel", "type": "exam", "date": "2026-10-12", "time": "14:00", "duration_seconds": 7200},
                {"title": "Rendu projet", "type": "deadline", "date": "2026-12-03", "time": null},
                {"title": "Examen final", "type": "exam", "date": "2026-12-18", "time": "09:00"},
                {"title": "TD", "type": "class_meeting", "date": "2026-11-20", "time": "08:00", "duration_seconds": 5400, "series_id": "td"},
                {"title": "TD", "type": "class_meeting", "date": "2026-11-27", "time": "08:00", "series_id": "td"}
            ]
        }))
        .unwrap()
    }

    #[test]
    fn review_and_calendar() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 13).unwrap();
        let r = Review::from_result(&result(), today);
        assert_eq!(r.classes.len(), 2);
        let mon_wed = format!("{}, {}", crate::time::weekday_short(chrono::Weekday::Mon), crate::time::weekday_short(chrono::Weekday::Wed));
        assert_eq!(r.classes[0].schedule_label(), format!("{mon_wed} · 10:00–11:15"));
        assert_eq!(r.classes[1].weekdays, [4]);
        assert_eq!(r.classes[1].end, NaiveTime::from_hms_opt(9, 30, 0).unwrap());
        assert_eq!(r.dates.iter().map(|d| (d.title.as_str(), d.include, d.past)).collect::<Vec<_>>(), [("Partiel", false, true), ("Rendu projet", true, false), ("Examen final", true, false)]);
        assert_eq!(r.dates[1].date_label(), crate::time::short_date(NaiveDate::from_ymd_opt(2026, 12, 3).unwrap()));
        assert_eq!(r.banner(), Banner::Review);
        assert!(!r.can_report());
        let now = crate::time::local_to_utc_ms(today.and_hms_opt(12, 0, 0).unwrap(), Paris);
        let (course, events) = r.to_calendar(Paris, "abc", now);
        assert_eq!(course.name, "CHIM 101");
        assert_eq!(course.color, color_for_name("CHIM 101"));
        assert_eq!(events.len(), 4);
        let to = crate::time::local_to_utc_ms(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap().and_time(NaiveTime::MIN), Paris);
        let lecture = events[0].occurrences(now, to, Paris, Persona::Student);
        // Lun/mer du 16 nov. au 16 déc. inclus : 10 séances.
        assert_eq!(lecture.len(), 10);
        assert!(lecture.iter().all(|o| o.course_id.as_deref() == Some("course-abc") && o.kind == EventKind::Course));
        assert!(events[2].start.is_date());
        assert_eq!(events[3].kind, Some(EventKind::Exam));
    }

    #[test]
    fn forms_and_banners() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 13).unwrap();
        let mut r = Review::from_result(&ExtractResult::default(), today);
        assert_eq!(r.banner(), Banner::NoDates);
        assert!(r.can_report());
        assert_eq!(r.effective_name(), nb_i18n::tr("calendar-new-course"));
        let t = |s| parse_hhmm(s).unwrap();
        let mut c = ClassItem { title: "Labo".into(), weekdays: vec![1], start: t("10:00"), end: t("09:00"), first_date: None, last_date: None, location: None, past: false };
        assert_eq!(r.upsert_class(None, c.clone()), Err(FormError::EndBeforeStart));
        c.weekdays.clear();
        assert_eq!(r.upsert_class(None, c.clone()), Err(FormError::MissingFields));
        let d = DateItem { title: "Vieux".into(), kind: EventKind::Exam, date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), time: None, duration_min: None, include: true, past: false };
        r.upsert_date(None, d).unwrap();
        assert!(!r.dates[0].include);
        r.toggle_date(0);
        assert!(!r.dates[0].include);
        assert_eq!(r.banner(), Banner::AllPast);
    }

    #[test]
    fn state_machine_and_failures() {
        let mut s = SyllabusImport::default();
        let now = 1_794_000_000_000;
        assert!(s.start(ImportSource::Settings, "big.pdf", &vec![b'%'; MAX_PDF_BYTES + 1], Paris, now).is_none());
        assert_eq!(s.phase, Phase::Failed { failure: Failure::PdfTooLarge { limit: "14 MB".into() } });
        assert!(s.start(ImportSource::Settings, "x.docx", b"PK\x03\x04", Paris, now).is_none());
        assert_eq!(s.phase, Phase::Failed { failure: Failure::InvalidPdf });
        let req = s.start(ImportSource::ManageEvents, "s.pdf", b"%PDF-1.7 hello", Paris, now).unwrap();
        assert_eq!(req.pdf_base64.as_deref(), Some("JVBERi0xLjcgaGVsbG8="));
        let a = req.attempt;
        assert!(s.on_failure(a, Failure::ServerBusy));
        assert_eq!(s.retry(), Some(a + 1));
        // Réponse tardive de la tentative précédente : ignorée.
        assert!(!s.on_result(a, &result(), NaiveDate::from_ymd_opt(2026, 11, 13).unwrap()));
        assert!(s.on_result(a + 1, &result(), NaiveDate::from_ymd_opt(2026, 11, 13).unwrap()));
        assert_eq!(s.phase, Phase::Review);
        assert!(s.submit().is_some());
        assert!(!s.close());
        s.submitted(false);
        assert!(s.submit_failed);
        assert!(s.close());
        assert_eq!(s.phase, Phase::Idle);

        assert_eq!(Failure::from_response(422, br#"{"error":{"code":"not_a_syllabus"}}"#), Failure::NotASyllabus);
        assert_eq!(Failure::from_response(403, br#"{"error":{"code":"quota_exceeded","details":{"resets_at_ms":5}}}"#), Failure::RateLimited { retry_at_ms: Some(5) });
        assert_eq!(Failure::from_response(403, br#"{"error":{"code":"ai_disabled"}}"#).view().primary, "close");
        assert!(!Failure::FeatureDisabled.view().can_report);
        assert_eq!(Failure::from_response(0, b"").view().title_key, None);
        assert_eq!(Failure::NotASyllabus.view().primary, "import_anyway");
        assert_eq!(Failure::from_response(500, b"oops"), Failure::Other { code: "http_500".into() });
        assert_eq!(base64(b"ab"), "YWI=");
    }
}

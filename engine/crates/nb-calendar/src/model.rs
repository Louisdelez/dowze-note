//! Modèle : événements (cours, examens, réunions, échéances), heures avec fuseau, récurrence
//! (RRULE + RDATE + EXDATE + exceptions `RECURRENCE-ID`), occurrences développées.

use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::rrule::RRule;
use crate::time::{local_to_utc_ms, Zone, DAY_MS};

/// Catégorie d'un événement (sections Cours / Examens / Autres de l'écran 49).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    /// Cours (séance récurrente, profil étudiant).
    Course,
    /// Examen, partiel, contrôle.
    Exam,
    /// Échéance, rendu de devoir.
    Deadline,
    /// Réunion (profil professionnel, lien de visioconférence ou participants).
    Meeting,
    /// Autre.
    Other,
}

/// Profil de l'utilisateur issu du sondage (02) : change les libellés et la catégorie par défaut
/// des séries récurrentes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Persona {
    #[default]
    Student,
    Professional,
}

/// Provenance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Google,
    Microsoft,
    Ics,
    /// Créé dans Dowze Note (formulaire « Ajouter un événement »).
    Manual,
    /// Issu d'un import de syllabus.
    Syllabus,
    /// Autre (fournisseur factice du serveur…).
    Other,
}

impl SourceKind {
    /// Préfixe des clés d'événement.
    pub fn prefix(self) -> &'static str {
        match self {
            SourceKind::Google => "google",
            SourceKind::Microsoft => "microsoft",
            SourceKind::Ics => "ics",
            SourceKind::Manual => "manual",
            SourceKind::Syllabus => "syllabus",
            SourceKind::Other => "other",
        }
    }

    /// Provenance d'après le préfixe d'une clé (`google:…`).
    pub fn from_key(key: &str) -> SourceKind {
        match key.split(':').next().unwrap_or("") {
            "google" => SourceKind::Google,
            "microsoft" => SourceKind::Microsoft,
            "ics" => SourceKind::Ics,
            "manual" | "dowze-note" => SourceKind::Manual,
            "syllabus" => SourceKind::Syllabus,
            _ => SourceKind::Other,
        }
    }
}

/// Réponse à l'invitation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Response {
    Accepted,
    Tentative,
    Declined,
    /// Pas encore répondu.
    NeedsAction,
    /// Pas d'invitation (événement personnel).
    #[default]
    None,
}

impl Response {
    /// Depuis les libellés Google (`accepted`, `needsAction`…), Graph (`accepted`,
    /// `tentativelyAccepted`, `notResponded`, `organizer`…) ou ICS (`PARTSTAT`).
    pub fn parse(s: &str) -> Response {
        match s.to_ascii_lowercase().replace(['-', '_'], "").as_str() {
            "accepted" | "organizer" => Response::Accepted,
            "tentative" | "tentativelyaccepted" => Response::Tentative,
            "declined" => Response::Declined,
            "needsaction" | "notresponded" => Response::NeedsAction,
            _ => Response::None,
        }
    }

    /// Libellé de fil (`accepted`…).
    pub fn as_str(self) -> &'static str {
        match self {
            Response::Accepted => "accepted",
            Response::Tentative => "tentative",
            Response::Declined => "declined",
            Response::NeedsAction => "needs_action",
            Response::None => "none",
        }
    }
}

/// Heure d'un événement : date (journée entière) ou date-heure locale dans un fuseau.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventTime {
    /// Journée entière.
    Date { date: NaiveDate },
    /// Date-heure locale.
    DateTime { local: NaiveDateTime, zone: Zone },
}

impl EventTime {
    /// Instant UTC (ms) ; une date vaut minuit dans le fuseau de l'utilisateur.
    pub fn to_utc_ms(&self, user: Tz) -> i64 {
        match self {
            EventTime::Date { date } => local_to_utc_ms(date.and_time(NaiveTime::MIN), user),
            EventTime::DateTime { local, zone } => zone.to_utc_ms(*local, user),
        }
    }

    /// Heure locale (dans son propre fuseau).
    pub fn local(&self) -> NaiveDateTime {
        match self {
            EventTime::Date { date } => date.and_time(NaiveTime::MIN),
            EventTime::DateTime { local, .. } => *local,
        }
    }

    /// Journée entière.
    pub fn is_date(&self) -> bool {
        matches!(self, EventTime::Date { .. })
    }

    /// Date-heure UTC.
    pub fn utc(ms: i64) -> EventTime {
        EventTime::DateTime { local: crate::time::utc(ms).naive_utc(), zone: Zone::Utc }
    }
}

/// Exception d'une série (`RECURRENCE-ID`) : occurrence déplacée, modifiée ou annulée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Override {
    /// Début d'origine de l'occurrence remplacée (`RECURRENCE-ID`).
    pub recurrence_id: EventTime,
    /// Occurrence annulée.
    #[serde(default)]
    pub cancelled: bool,
    #[serde(default)]
    pub start: Option<EventTime>,
    #[serde(default)]
    pub end: Option<EventTime>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub join_url: Option<String>,
}

/// Événement (série ou ponctuel).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Identifiant stable dans sa source (UID ICS, id Google / Graph, uuid local).
    pub uid: String,
    pub source: SourceKind,
    #[serde(default)]
    pub calendar_id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub join_url: Option<String>,
    /// Catégorie explicite ; sinon déduite ([`infer_kind`]).
    #[serde(default)]
    pub kind: Option<EventKind>,
    pub start: EventTime,
    #[serde(default)]
    pub end: Option<EventTime>,
    /// Durée si `end` est absent (ICS `DURATION`).
    #[serde(default)]
    pub duration_ms: Option<i64>,
    #[serde(default)]
    pub rrule: Option<RRule>,
    #[serde(default)]
    pub rdates: Vec<EventTime>,
    #[serde(default)]
    pub exdates: Vec<EventTime>,
    #[serde(default)]
    pub overrides: Vec<Override>,
    #[serde(default)]
    pub attendees_count: u32,
    #[serde(default)]
    pub my_response: Response,
    /// Événement annulé (série entière).
    #[serde(default)]
    pub cancelled: bool,
    /// Cours de rattachement (examens, séances issues d'un syllabus).
    #[serde(default)]
    pub course_id: Option<String>,
    /// Série d'appartenance d'une occurrence déjà développée par le fournisseur (Graph
    /// `seriesMasterId`) : la clé de série devient `{source}:{series_uid}`.
    #[serde(default)]
    pub series_uid: Option<String>,
    /// Dernière modification connue (ms).
    #[serde(default)]
    pub updated_ms: Option<i64>,
}

/// Occurrence développée, au format de fil de `GET /v1/calendar/events` (api-serveur §16),
/// enrichi de `kind`, `source` et `course_id`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Occurrence {
    /// Clé stable de l'occurrence.
    pub event_key: String,
    /// Série (événement récurrent) : un dossier par série.
    #[serde(default)]
    pub series_key: Option<String>,
    pub title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    #[serde(default)]
    pub all_day: bool,
    #[serde(default)]
    pub attendees_count: u32,
    #[serde(default = "default_response")]
    pub my_response: String,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub join_url: Option<String>,
    #[serde(default = "default_kind")]
    pub kind: EventKind,
    #[serde(default = "default_source")]
    pub source: SourceKind,
    #[serde(default)]
    pub course_id: Option<String>,
}

fn default_response() -> String {
    "none".into()
}
fn default_kind() -> EventKind {
    EventKind::Other
}
fn default_source() -> SourceKind {
    SourceKind::Other
}

impl Occurrence {
    /// Réponse.
    pub fn response(&self) -> Response {
        Response::parse(&self.my_response)
    }
    /// Une occurrence est une réunion (bouton « Enregistrer ») si elle a un lien de visio, des
    /// participants, ou la catégorie réunion.
    pub fn is_meeting(&self) -> bool {
        self.join_url.is_some() || self.attendees_count >= 2 || self.kind == EventKind::Meeting
    }
    /// Vrai si l'occurrence chevauche `[from, to)`.
    pub fn overlaps(&self, from: i64, to: i64) -> bool {
        self.end_ms.max(self.start_ms + 1) > from && self.start_ms < to
    }
}

/// Mots-clés d'examen (fr, en, es, de) ; comparaison sur le titre en minuscules, par mot.
const EXAM_WORDS: &[&str] = &[
    "examen", "exam", "exams", "examens", "partiel", "partiels", "midterm", "final", "finals", "quiz", "test", "contrôle", "controle", "interro", "interrogation", "ds", "concours",
    "évaluation", "evaluation", "prüfung", "klausur", "parcial", "oral",
];
/// Mots-clés d'échéance.
const DEADLINE_WORDS: &[&str] = &["rendu", "remise", "deadline", "due", "échéance", "echeance", "devoir", "devoirs", "assignment", "homework", "dm", "projet", "project", "submission", "abgabe", "entrega"];

fn words(title: &str) -> Vec<String> {
    title.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// Catégorie déduite (écran 49 §4.5) : mot-clé d'examen → examen ; d'échéance → échéance ;
/// récurrent → cours (étudiant) ou réunion (professionnel) ; lien de visio ou participants →
/// réunion ; sinon autre.
pub fn infer_kind(title: &str, recurring: bool, has_join_url: bool, attendees: u32, persona: Persona) -> EventKind {
    let w = words(title);
    if w.iter().any(|x| EXAM_WORDS.contains(&x.as_str())) {
        return EventKind::Exam;
    }
    if !recurring && w.iter().any(|x| DEADLINE_WORDS.contains(&x.as_str())) {
        return EventKind::Deadline;
    }
    if recurring {
        return match persona {
            Persona::Student if !has_join_url && attendees < 3 => EventKind::Course,
            _ => EventKind::Meeting,
        };
    }
    if has_join_url || attendees >= 2 {
        return EventKind::Meeting;
    }
    EventKind::Other
}

impl Event {
    /// Nouvel événement ponctuel.
    pub fn new(source: SourceKind, uid: impl Into<String>, title: impl Into<String>, start: EventTime, end: Option<EventTime>) -> Event {
        Event {
            uid: uid.into(),
            source,
            calendar_id: None,
            title: title.into(),
            description: None,
            location: None,
            join_url: None,
            kind: None,
            start,
            end,
            duration_ms: None,
            rrule: None,
            rdates: Vec::new(),
            exdates: Vec::new(),
            overrides: Vec::new(),
            attendees_count: 0,
            my_response: Response::None,
            cancelled: false,
            course_id: None,
            series_uid: None,
            updated_ms: None,
        }
    }

    /// Série (règle ou dates supplémentaires).
    pub fn is_recurring(&self) -> bool {
        self.rrule.is_some() || !self.rdates.is_empty()
    }

    /// Clé de série (`google:abc`) si l'événement est récurrent.
    pub fn series_key(&self) -> Option<String> {
        match &self.series_uid {
            Some(s) => Some(format!("{}:{}", self.source.prefix(), s)),
            None => self.is_recurring().then(|| format!("{}:{}", self.source.prefix(), self.uid)),
        }
    }

    /// Catégorie effective.
    pub fn effective_kind(&self, persona: Persona) -> EventKind {
        self.kind.unwrap_or_else(|| infer_kind(&self.title, self.is_recurring() || self.series_uid.is_some(), self.join_url.is_some(), self.attendees_count, persona))
    }

    /// Durée nominale en heure locale (une réunion 9 h–10 h reste 9 h–10 h après un changement
    /// d'heure) ; `None` si le début et la fin sont dans des fuseaux différents.
    fn local_duration(&self) -> Option<Duration> {
        match (&self.start, &self.end) {
            (EventTime::Date { date: a }, Some(EventTime::Date { date: b })) => Some(Duration::days((*b - *a).num_days().max(1))),
            (EventTime::Date { .. }, None) => Some(Duration::milliseconds(self.duration_ms.unwrap_or(DAY_MS).max(DAY_MS))),
            (EventTime::DateTime { local: a, zone: za }, Some(EventTime::DateTime { local: b, zone: zb })) if za == zb => Some((*b - *a).max(Duration::zero())),
            (EventTime::DateTime { .. }, None) => Some(Duration::milliseconds(self.duration_ms.unwrap_or(0).max(0))),
            _ => None,
        }
    }

    fn exact_duration_ms(&self, user: Tz) -> i64 {
        match &self.end {
            Some(e) => (e.to_utc_ms(user) - self.start.to_utc_ms(user)).max(0),
            None => self.duration_ms.unwrap_or(if self.start.is_date() { DAY_MS } else { 0 }),
        }
    }

    /// Occurrences qui chevauchent `[from_ms, to_ms)`, triées. `user` : fuseau de l'utilisateur
    /// (journées entières, heures flottantes).
    pub fn occurrences(&self, from_ms: i64, to_ms: i64, user: Tz, persona: Persona) -> Vec<Occurrence> {
        if self.cancelled || to_ms <= from_ms {
            return Vec::new();
        }
        let kind = self.effective_kind(persona);
        let series_key = self.series_key();
        let all_day = self.start.is_date();
        let zone = match &self.start {
            EventTime::DateTime { zone, .. } => zone.clone(),
            EventTime::Date { .. } => Zone::Floating,
        };
        let to_utc = |l: NaiveDateTime| zone.to_utc_ms(l, user);
        let local_dur = self.local_duration();
        let exact = self.exact_duration_ms(user);
        let end_of = |start_local: NaiveDateTime, start_ms: i64| -> i64 {
            match local_dur {
                Some(d) => to_utc(start_local + d).max(start_ms),
                None => start_ms + exact,
            }
        };
        let make = |key_ms: Option<i64>, start_ms: i64, end_ms: i64, title: &str, location: &Option<String>, join: &Option<String>| Occurrence {
            event_key: match key_ms {
                Some(k) => format!("{}:{}@{}", self.source.prefix(), self.uid, k),
                None => format!("{}:{}", self.source.prefix(), self.uid),
            },
            series_key: series_key.clone(),
            title: title.to_string(),
            start_ms,
            end_ms,
            all_day,
            attendees_count: self.attendees_count,
            my_response: self.my_response.as_str().to_string(),
            location: location.clone(),
            join_url: join.clone(),
            kind,
            source: self.source,
            course_id: self.course_id.clone(),
        };

        let mut out = Vec::new();
        if !self.is_recurring() {
            let s = self.start.to_utc_ms(user);
            let o = make(None, s, end_of(self.start.local(), s), &self.title, &self.location, &self.join_url);
            if o.overlaps(from_ms, to_ms) {
                out.push(o);
            }
            return out;
        }

        // Début local de la série ; on développe jusqu'à la fin de la fenêtre (+ marge de durée).
        let dtstart = self.start.local();
        let stop_local = zone.to_local(to_ms, user) + Duration::days(1);
        let mut starts: Vec<NaiveDateTime> = match &self.rrule {
            Some(r) => r.expand(dtstart, stop_local, &to_utc),
            None => vec![dtstart],
        };
        for r in &self.rdates {
            let l = match r {
                EventTime::Date { date } => date.and_time(dtstart.time()),
                EventTime::DateTime { local, zone: z } => zone.to_local(z.to_utc_ms(*local, user), user),
            };
            starts.push(l);
        }
        starts.sort();
        starts.dedup();
        let ex_ms: Vec<i64> = self.exdates.iter().filter(|e| !e.is_date()).map(|e| e.to_utc_ms(user)).collect();
        let ex_days: Vec<NaiveDate> = self.exdates.iter().filter_map(|e| if let EventTime::Date { date } = e { Some(*date) } else { None }).collect();
        let overridden: Vec<i64> = self.overrides.iter().filter(|o| !o.recurrence_id.is_date()).map(|o| o.recurrence_id.to_utc_ms(user)).collect();
        let overridden_days: Vec<NaiveDate> = self.overrides.iter().filter_map(|o| if let EventTime::Date { date } = &o.recurrence_id { Some(*date) } else { None }).collect();
        for l in starts {
            let s = to_utc(l);
            let day_match = all_day && (ex_days.contains(&l.date()) || overridden_days.contains(&l.date()));
            let date_ex = !all_day && ex_days.contains(&l.date());
            if ex_ms.contains(&s) || day_match || date_ex || overridden.contains(&s) {
                continue;
            }
            let e = end_of(l, s);
            let o = make(Some(s), s, e, &self.title, &self.location, &self.join_url);
            if o.overlaps(from_ms, to_ms) {
                out.push(o);
            }
        }
        for ov in self.overrides.iter().filter(|o| !o.cancelled) {
            let rid = ov.recurrence_id.to_utc_ms(user);
            let start = ov.start.clone().unwrap_or_else(|| ov.recurrence_id.clone());
            let s = start.to_utc_ms(user);
            let e = match &ov.end {
                Some(e) => e.to_utc_ms(user).max(s),
                None => s + exact,
            };
            let title = ov.title.clone().unwrap_or_else(|| self.title.clone());
            let loc = ov.location.clone().or_else(|| self.location.clone());
            let join = ov.join_url.clone().or_else(|| self.join_url.clone());
            let o = make(Some(rid), s, e, &title, &loc, &join);
            if o.overlaps(from_ms, to_ms) {
                out.push(o);
            }
        }
        out.sort_by(|a, b| a.start_ms.cmp(&b.start_ms).then_with(|| a.event_key.cmp(&b.event_key)));
        out
    }

    /// Résumé de récurrence pour la ligne de groupe (« lun mer », « tous les jours »…), dans la
    /// langue globale.
    pub fn recurrence_label(&self) -> Option<String> {
        use crate::rrule::Freq;
        let r = self.rrule.as_ref()?;
        Some(match r.freq {
            Freq::Weekly if !r.by_day.is_empty() => {
                let mut days: Vec<_> = r.by_day.iter().map(|(_, w)| *w).collect();
                days.sort_by_key(|w| w.num_days_from_monday());
                days.dedup();
                if days.len() == 7 {
                    nb_i18n::tr("calendar-recurrence-daily")
                } else if days.len() == 5 && days.iter().all(|w| w.num_days_from_monday() < 5) {
                    nb_i18n::tr("calendar-recurrence-weekdays")
                } else if days.len() == 2 && days.iter().all(|w| w.num_days_from_monday() >= 5) {
                    nb_i18n::tr("calendar-recurrence-weekends")
                } else {
                    days.iter().map(|w| crate::time::weekday_short(*w)).collect::<Vec<_>>().join(" ")
                }
            }
            Freq::Weekly if r.interval == 2 => nb_i18n::tr("calendar-recurrence-every-two-weeks"),
            Freq::Weekly => nb_i18n::tr("calendar-recurrence-weekly"),
            Freq::Daily if r.by_day.len() == 5 => nb_i18n::tr("calendar-recurrence-weekdays"),
            Freq::Daily => nb_i18n::tr("calendar-recurrence-daily"),
            Freq::Monthly => nb_i18n::tr("calendar-recurrence-monthly"),
            Freq::Yearly => nb_i18n::tr("calendar-recurrence-yearly"),
            Freq::Hourly | Freq::Minutely => nb_i18n::tr("calendar-recurrence-frequent"),
        })
    }
}

/// Cours (créé à la main, depuis un syllabus ou depuis une série du calendrier). Un cours possède
/// un dossier de bibliothèque ; ses séances et examens sont des [`Event`] avec `course_id`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub id: String,
    pub name: String,
    /// Couleur `0xRRGGBBAA`, dérivée du nom (écran 50 : pastille de couleur).
    pub color: u32,
    #[serde(default)]
    pub meeting_time_line: Option<String>,
    /// Série du calendrier d'origine (`google:abc`) le cas échéant.
    #[serde(default)]
    pub series_key: Option<String>,
    pub source: SourceKind,
    pub created_ms: i64,
}

/// Palette des pastilles de cours (12 teintes lisibles sur fond clair et sombre).
pub const COURSE_PALETTE: [u32; 12] = [
    0xE5_48_4D_FF, 0xF7_6B_15_FF, 0xFF_C5_3D_FF, 0x46_A7_58_FF, 0x12_A5_94_FF, 0x00_90_FF_FF, 0x3E_63_DD_FF, 0x8E_4E_C6_FF, 0xD6_40_9F_FF, 0x97_83_65_FF, 0x6F_6E_77_FF, 0x29_A3_83_FF,
];

/// Couleur stable d'un nom de cours (FNV-1a sur le nom normalisé).
pub fn color_for_name(name: &str) -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    for b in name.trim().to_lowercase().bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    COURSE_PALETTE[(h % COURSE_PALETTE.len() as u32) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono_tz::Europe::Paris;

    fn local(s: &str) -> NaiveDateTime {
        crate::rrule::parse_ics_datetime(s).unwrap().0
    }

    #[test]
    fn weekly_course_keeps_local_time_across_dst() {
        let z = Zone::Named("Europe/Paris".into());
        let mut e = Event::new(
            SourceKind::Ics,
            "chim",
            "Chimie",
            EventTime::DateTime { local: local("20261019T090000"), zone: z.clone() },
            Some(EventTime::DateTime { local: local("20261019T101500"), zone: z }),
        );
        e.rrule = Some(RRule::parse("FREQ=WEEKLY;COUNT=3").unwrap());
        let from = local("20261001T000000").and_utc().timestamp_millis();
        let to = local("20261201T000000").and_utc().timestamp_millis();
        let occ = e.occurrences(from, to, Paris, Persona::Student);
        assert_eq!(occ.len(), 3);
        // 19 oct. : CEST (UTC+2) → 07:00 UTC ; 26 oct. : CET (UTC+1) → 08:00 UTC.
        assert_eq!(crate::time::utc(occ[0].start_ms).format("%H:%M").to_string(), "07:00");
        assert_eq!(crate::time::utc(occ[1].start_ms).format("%H:%M").to_string(), "08:00");
        assert_eq!(occ[1].end_ms - occ[1].start_ms, 75 * 60_000);
        assert_eq!(occ[0].kind, EventKind::Course);
        assert_eq!(occ[0].series_key.as_deref(), Some("ics:chim"));
    }

    #[test]
    fn exdate_and_override() {
        let mut e = Event::new(SourceKind::Google, "s", "Point équipe", EventTime::DateTime { local: local("20261102T090000"), zone: Zone::Utc }, Some(EventTime::DateTime { local: local("20261102T093000"), zone: Zone::Utc }));
        e.rrule = Some(RRule::parse("FREQ=DAILY;COUNT=5").unwrap());
        e.exdates.push(EventTime::DateTime { local: local("20261103T090000"), zone: Zone::Utc });
        let moved = local("20261104T090000").and_utc().timestamp_millis();
        e.overrides.push(Override {
            recurrence_id: EventTime::utc(moved),
            cancelled: false,
            start: Some(EventTime::DateTime { local: local("20261104T140000"), zone: Zone::Utc }),
            end: Some(EventTime::DateTime { local: local("20261104T150000"), zone: Zone::Utc }),
            title: Some("Point équipe (déplacé)".into()),
            location: None,
            join_url: None,
        });
        e.overrides.push(Override { recurrence_id: EventTime::DateTime { local: local("20261105T090000"), zone: Zone::Utc }, cancelled: true, start: None, end: None, title: None, location: None, join_url: None });
        let occ = e.occurrences(0, i64::MAX / 2, Paris, Persona::Professional);
        let titles: Vec<_> = occ.iter().map(|o| (crate::time::utc(o.start_ms).format("%d %H").to_string(), o.title.as_str())).collect();
        assert_eq!(titles, [("02 09".to_string(), "Point équipe"), ("04 14".to_string(), "Point équipe (déplacé)"), ("06 09".to_string(), "Point équipe")]);
        assert_eq!(occ[1].event_key, format!("google:s@{moved}"));
        assert_eq!(occ[0].kind, EventKind::Meeting);
    }

    #[test]
    fn all_day_in_user_zone_and_kind() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let e = Event::new(SourceKind::Ics, "x", "Partiel de chimie", EventTime::Date { date: d }, None);
        let occ = e.occurrences(0, i64::MAX / 2, Paris, Persona::Student);
        assert_eq!(occ.len(), 1);
        assert!(occ[0].all_day);
        assert_eq!(occ[0].end_ms - occ[0].start_ms, DAY_MS);
        assert_eq!(crate::time::local_date(occ[0].start_ms, Paris), d);
        assert_eq!(occ[0].kind, EventKind::Exam);
        assert_eq!(infer_kind("Rendu du projet", false, false, 0, Persona::Student), EventKind::Deadline);
        assert_eq!(infer_kind("Sync", false, true, 0, Persona::Student), EventKind::Meeting);
        assert_eq!(color_for_name("CHIM 101"), color_for_name(" chim 101 "));
    }
}

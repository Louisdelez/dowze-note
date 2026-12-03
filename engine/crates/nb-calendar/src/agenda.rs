//! État persisté du calendrier (tranche `calendar`, etats-ui §5.1) et requêtes : bloc « À venir »
//! de l'Accueil (écran 49 §4.4), groupes de « Mettre à jour les événements » (§4.5), sections
//! Cours / Examens / Autres.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, NaiveDate, NaiveTime, Weekday};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::model::{Course, Event, EventKind, EventTime, Occurrence, Persona, SourceKind};
use crate::rrule::RRule;
use crate::time::{day_start_ms, local_date, Zone, MINUTE_MS};

/// Seuil de « Commence bientôt » (question ouverte n°1 de l'écran 49 ; valeur à nous).
pub const STARTING_SOON_MS: i64 = 15 * MINUTE_MS;

/// Lien ICS connecté (un seul à la fois).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IcsLink {
    pub url: String,
    pub host: String,
    /// Abonnement côté serveur (synchronisé entre appareils), sinon lu par le client.
    #[serde(default)]
    pub subscription_id: Option<String>,
    #[serde(default)]
    pub last_fetched_ms: Option<i64>,
}

/// Partie persistée de la tranche `calendar`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalendarState {
    pub persona: Persona,
    /// Événements créés dans Dowze Note (`manualEvents`).
    pub manual_events: Vec<Event>,
    /// Cours (`syllabusCourses` + cours créés à la main).
    pub courses: Vec<Course>,
    /// Séances, examens et échéances des cours (source `Syllabus`).
    pub course_events: Vec<Event>,
    /// Séries qu'on ne suit plus (`deselectedGroupKeys`).
    pub deselected_groups: BTreeSet<String>,
    /// Séries masquées (`dismissedGroupKeys`).
    pub dismissed_groups: BTreeSet<String>,
    /// Notification avant le début, par série ou événement (`seriesNotify`) ; absent = défaut.
    pub series_notify: BTreeMap<String, bool>,
    /// Dossier créé par série ou par cours (`createdFolderIds`).
    pub created_folders: BTreeMap<String, String>,
    /// Note créée par occurrence (`createdNoteIds`).
    pub created_notes: BTreeMap<String, String>,
    /// Flux ICS lu par le client.
    pub ics_link: Option<IcsLink>,
    /// Événements du flux ICS (copie locale, hors ligne).
    pub ics_events: Vec<Event>,
    /// Étape d'onboarding franchie (`gatePassed`).
    pub gate_passed: bool,
    /// « Je n'ai pas de calendrier ».
    pub has_chosen_no_calendar: bool,
    /// Consentement d'enregistrement confirmé (modale `recordingConsent` au premier
    /// enregistrement).
    pub recording_consent_given: bool,
    /// Cours pour lesquels la question « ajouter à Google Agenda ? » a eu une réponse.
    pub syllabus_copy_answered: BTreeSet<String>,
    /// Événements manuels envoyés au serveur (`/v1/calendar/manual-events`) : uid local →
    /// identifiant du serveur. L'occurrence locale reste celle qu'on affiche ; celle que rend le
    /// serveur pour le même identifiant est écartée (jamais deux fois).
    pub manual_server_ids: BTreeMap<String, String>,
    /// Envois en attente vers le serveur (rejoués après un échec réseau).
    pub manual_outbox: Vec<ManualOp>,
    /// Dernières occurrences reçues du serveur (affichage hors ligne).
    pub cached_remote: Vec<Occurrence>,
    pub last_fetched_ms: Option<i64>,
}

impl CalendarState {
    /// Clé de stockage dans les réglages de `nb-store`.
    pub const KEY: &'static str = "calendar.state";

    /// Lit l'état (JSON) ; défaut si absent ou illisible.
    pub fn from_bytes(b: &[u8]) -> CalendarState {
        serde_json::from_slice(b).unwrap_or_default()
    }

    /// Écrit l'état (JSON).
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    /// Événements locaux (manuels, cours, ICS lu par le client).
    pub fn local_events(&self) -> impl Iterator<Item = &Event> {
        self.manual_events.iter().chain(self.course_events.iter()).chain(self.ics_events.iter())
    }

    /// Toutes les occurrences de `[from, to)` : celles du serveur (déjà développées) et celles des
    /// événements locaux, sans doublon de clé, triées.
    pub fn occurrences(&self, remote: &[Occurrence], from: i64, to: i64, tz: Tz) -> Vec<Occurrence> {
        let mut out: Vec<Occurrence> = remote.iter().filter(|o| o.overlaps(from, to)).cloned().collect();
        let mut seen: BTreeSet<String> = out.iter().map(|o| o.event_key.clone()).collect();
        for e in self.local_events() {
            for o in e.occurrences(from, to, tz, self.persona) {
                if seen.insert(o.event_key.clone()) {
                    out.push(o);
                }
            }
        }
        out.sort_by(|a, b| a.start_ms.cmp(&b.start_ms).then_with(|| a.event_key.cmp(&b.event_key)));
        out
    }

    /// Clé de groupe d'une occurrence (série, sinon l'occurrence elle-même).
    pub fn group_key(o: &Occurrence) -> String {
        o.series_key.clone().unwrap_or_else(|| o.event_key.clone())
    }

    /// Vrai si l'occurrence est suivie (groupe ni désélectionné ni masqué).
    pub fn is_followed(&self, o: &Occurrence) -> bool {
        let g = Self::group_key(o);
        !self.deselected_groups.contains(&g) && !self.dismissed_groups.contains(&g)
    }

    /// Notification activée pour la série (défaut : oui, sauf journées entières et refus).
    pub fn notify_enabled(&self, o: &Occurrence) -> bool {
        let g = Self::group_key(o);
        self.series_notify.get(&g).copied().unwrap_or(!o.all_day && o.response() != crate::model::Response::Declined)
    }

    /// Note déjà créée pour l'occurrence.
    pub fn note_for(&self, event_key: &str) -> Option<&str> {
        self.created_notes.get(event_key).map(String::as_str)
    }

    /// Ajoute un événement manuel (formulaire « Ajouter un événement personnalisé ») ; franchit
    /// l'étape d'onboarding.
    pub fn add_manual(&mut self, form: &ManualEventForm, tz: Tz, id: &str, now: i64) -> Result<Event, FormError> {
        let e = form.to_event_at(tz, id, self.persona, local_date(now, tz))?;
        self.manual_events.push(e.clone());
        self.gate_passed = true;
        Ok(e)
    }

    /// Retire un événement local (manuel ou de cours) par son uid.
    pub fn remove_local(&mut self, uid: &str) -> bool {
        let n = self.manual_events.len() + self.course_events.len();
        self.manual_events.retain(|e| e.uid != uid);
        self.course_events.retain(|e| e.uid != uid);
        n != self.manual_events.len() + self.course_events.len()
    }

    /// Déconnexion (`disconnect` / `resetCalendar`) : événements distants, choix de séries et
    /// préférences de notification effacés ; les éléments manuels et les cours restent.
    pub fn reset_remote(&mut self) {
        self.cached_remote.clear();
        self.last_fetched_ms = None;
        self.deselected_groups.retain(|g| g.starts_with("manual:") || g.starts_with("syllabus:"));
        self.series_notify.retain(|g, _| g.starts_with("manual:") || g.starts_with("syllabus:"));
    }
}

// ------------------------------------------------------------------------- formulaire d'ajout

/// Opération sur un événement manuel, à envoyer au serveur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ManualOp {
    /// Créer l'événement local `uid` (corps calculé à l'envoi).
    Create { uid: String },
    /// Supprimer l'événement du serveur `server_id`.
    Delete { server_id: String },
}

/// Identifiant du serveur d'une occurrence d'événement manuel (`dowze-note:<id>:<début>`).
pub fn manual_server_id(o: &Occurrence) -> Option<&str> {
    o.event_key.strip_prefix("dowze-note:").map(|r| r.split(':').next().unwrap_or(r))
}

/// Formulaire « Ajouter un événement personnalisé » (écran 49 §4.5).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManualEventForm {
    pub name: String,
    /// « Se répète chaque semaine ».
    pub repeats: bool,
    /// Date (non répété).
    pub date: Option<NaiveDate>,
    /// Jours (répété), 0 = lundi.
    pub days: Vec<u32>,
    /// Heure de début.
    pub time: Option<NaiveTime>,
    /// Durée (défaut 60 min).
    pub duration_min: Option<u32>,
}

/// Raccourcis de fréquence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Daily,
    Weekdays,
    Weekends,
}

impl Frequency {
    /// Jours préremplis (0 = lundi).
    pub fn days(self) -> Vec<u32> {
        match self {
            Frequency::Daily => (0..7).collect(),
            Frequency::Weekdays => (0..5).collect(),
            Frequency::Weekends => vec![5, 6],
        }
    }
}

/// Erreur du formulaire (`calendarAddEventHint`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormError {
    MissingName,
    MissingTime,
    MissingDateOrDays,
}

fn weekday_of(i: u32) -> Weekday {
    [Weekday::Mon, Weekday::Tue, Weekday::Wed, Weekday::Thu, Weekday::Fri, Weekday::Sat, Weekday::Sun][(i % 7) as usize]
}

impl ManualEventForm {
    /// Validation : nom non blanc, heure, et date (ponctuel) ou au moins un jour (répété).
    pub fn validate(&self) -> Result<(), FormError> {
        if self.name.trim().is_empty() {
            return Err(FormError::MissingName);
        }
        if self.time.is_none() {
            return Err(FormError::MissingTime);
        }
        if (self.repeats && self.days.is_empty()) || (!self.repeats && self.date.is_none()) {
            return Err(FormError::MissingDateOrDays);
        }
        Ok(())
    }

    /// Le bouton « Ajouter » est actif.
    pub fn can_submit(&self) -> bool {
        self.validate().is_ok()
    }

    /// Événement (`manual-<id>`). Un événement répété commence au prochain jour choisi à partir
    /// d'aujourd'hui (`today` dans `tz`).
    pub fn to_event_at(&self, tz: Tz, id: &str, persona: Persona, today: NaiveDate) -> Result<Event, FormError> {
        self.validate()?;
        let time = self.time.unwrap_or(NaiveTime::MIN);
        let dur = chrono::Duration::minutes(i64::from(self.duration_min.unwrap_or(60).max(5)));
        let zone = Zone::Named(tz.name().to_string());
        let (start_date, rrule) = if self.repeats {
            let mut days: Vec<u32> = self.days.iter().map(|d| d % 7).collect();
            days.sort();
            days.dedup();
            let first = (0..7).map(|k| today + chrono::Duration::days(k)).find(|d| days.contains(&d.weekday().num_days_from_monday())).unwrap_or(today);
            (first, Some(RRule::weekly(&days.iter().map(|d| weekday_of(*d)).collect::<Vec<_>>())))
        } else {
            (self.date.unwrap_or(today), None)
        };
        let start = start_date.and_time(time);
        let mut e = Event::new(
            SourceKind::Manual,
            format!("manual-{id}"),
            self.name.trim(),
            EventTime::DateTime { local: start, zone: zone.clone() },
            Some(EventTime::DateTime { local: start + dur, zone }),
        );
        e.rrule = rrule;
        // Catégorie déduite : récurrent → cours / réunion ; mot-clé → examen ; sinon autre.
        e.kind = Some(e.effective_kind(persona));
        Ok(e)
    }
}

// ------------------------------------------------------------------------- bloc « À venir »

/// État d'une ligne (étiquettes `calendarHappeningNow`, `calendarStartingSoon`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Timing {
    HappeningNow,
    StartingSoon,
    Later,
    Ended,
}

/// Action principale d'une ligne (§4.4) : note déjà créée → ouvrir ; réunion → enregistrer ;
/// sinon démarrer une note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PrimaryAction {
    OpenNote { note_id: String },
    Record,
    StartNote,
}

/// Ligne du bloc « À venir ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpcomingItem {
    pub occurrence: Occurrence,
    pub timing: Timing,
    pub action: PrimaryAction,
    /// « Rejoindre aussi la réunion ? » (lien présent).
    pub can_join: bool,
    /// Cloche : notification activée.
    pub notify: bool,
    /// Minutes avant le début (négatif : commencé).
    pub minutes_until_start: i64,
}

/// Jour affiché (pagination jour par jour).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayView {
    /// 0 = aujourd'hui.
    pub day_offset: i64,
    pub date: NaiveDate,
    /// « Aujourd'hui », « Demain » ou « lun 16 nov. ».
    pub label: String,
    pub items: Vec<UpcomingItem>,
    /// « Plus d'événements aujourd'hui » (aujourd'hui, et tout est passé ou rien n'est prévu).
    pub no_more_today: bool,
}

/// Étiquette temporelle d'une occurrence.
pub fn timing(o: &Occurrence, now: i64) -> Timing {
    if o.end_ms.max(o.start_ms + 1) <= now {
        Timing::Ended
    } else if o.start_ms <= now {
        Timing::HappeningNow
    } else if o.start_ms - now <= STARTING_SOON_MS {
        Timing::StartingSoon
    } else {
        Timing::Later
    }
}

/// Ligne pour une occurrence.
pub fn item(state: &CalendarState, o: &Occurrence, now: i64) -> UpcomingItem {
    let action = match state.note_for(&o.event_key) {
        Some(n) => PrimaryAction::OpenNote { note_id: n.to_string() },
        None if o.is_meeting() => PrimaryAction::Record,
        None => PrimaryAction::StartNote,
    };
    UpcomingItem {
        occurrence: o.clone(),
        timing: timing(o, now),
        action,
        can_join: o.join_url.is_some(),
        notify: state.notify_enabled(o),
        minutes_until_start: (o.start_ms - now).div_euclid(MINUTE_MS),
    }
}

/// Prochaines occurrences suivies, non terminées, déclinées exclues ; au plus `limit`.
pub fn upcoming(state: &CalendarState, occs: &[Occurrence], now: i64, limit: usize) -> Vec<UpcomingItem> {
    occs.iter()
        .filter(|o| state.is_followed(o) && o.response() != crate::model::Response::Declined)
        .filter(|o| timing(o, now) != Timing::Ended)
        .take(limit)
        .map(|o| item(state, o, now))
        .collect()
}

/// Libellé d'un jour.
pub fn day_label(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => nb_i18n::tr("day-today"),
        1 => nb_i18n::tr("day-tomorrow"),
        _ => crate::time::weekday_date(date),
    }
}

/// Vue d'un jour (`day_offset` jours après aujourd'hui, dans `tz`). Aujourd'hui, les occurrences
/// terminées sont retirées ; les journées entières sont placées en tête.
pub fn day_view(state: &CalendarState, occs: &[Occurrence], now: i64, tz: Tz, day_offset: i64) -> DayView {
    let start = day_start_ms(now, tz, day_offset);
    let end = day_start_ms(now, tz, day_offset + 1);
    let today = local_date(now, tz);
    let date = local_date(start, tz);
    let mut items: Vec<UpcomingItem> = occs
        .iter()
        .filter(|o| o.overlaps(start, end) && state.is_followed(o) && o.response() != crate::model::Response::Declined)
        .filter(|o| day_offset != 0 || timing(o, now) != Timing::Ended)
        .map(|o| item(state, o, now))
        .collect();
    items.sort_by_key(|i| (!i.occurrence.all_day, i.occurrence.start_ms));
    DayView { day_offset, date, label: day_label(date, today), no_more_today: day_offset == 0 && items.iter().all(|i| i.occurrence.all_day), items }
}

// ------------------------------------------------------------------------- groupes et sections

/// Groupe de « Mettre à jour les événements » : une série (ou un événement ponctuel).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventGroup {
    pub group_key: String,
    pub title: String,
    /// « lun mer », « hebdo »… ; `None` pour un événement ponctuel.
    pub recurrence: Option<String>,
    pub kind: EventKind,
    pub source: SourceKind,
    /// Interrupteur (`calendarToggleEvent`).
    pub selected: bool,
    pub occurrences: u32,
    pub next_start_ms: i64,
    /// « Ajouté par vous » (événement manuel).
    pub added_by_you: bool,
}

/// Section (Cours / Examens / Autres).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Classes,
    Exams,
    Other,
}

/// Section d'une catégorie.
pub fn section_of(k: EventKind) -> Section {
    match k {
        EventKind::Course | EventKind::Meeting => Section::Classes,
        EventKind::Exam | EventKind::Deadline => Section::Exams,
        EventKind::Other => Section::Other,
    }
}

/// Groupes des occurrences (masqués exclus), par section puis par prochain début.
pub fn groups(state: &CalendarState, occs: &[Occurrence], now: i64) -> Vec<EventGroup> {
    let mut map: BTreeMap<String, EventGroup> = BTreeMap::new();
    let labels: BTreeMap<String, Option<String>> = state.local_events().filter_map(|e| e.series_key().map(|k| (k, e.recurrence_label()))).collect();
    for o in occs.iter().filter(|o| o.end_ms > now) {
        let key = CalendarState::group_key(o);
        if state.dismissed_groups.contains(&key) {
            continue;
        }
        let g = map.entry(key.clone()).or_insert_with(|| EventGroup {
            group_key: key.clone(),
            title: o.title.clone(),
            recurrence: o.series_key.as_ref().map(|k| labels.get(k).cloned().flatten().unwrap_or_else(|| nb_i18n::tr("calendar-recurrence-recurring"))),
            kind: o.kind,
            source: o.source,
            selected: !state.deselected_groups.contains(&key),
            occurrences: 0,
            next_start_ms: o.start_ms,
            added_by_you: o.source == SourceKind::Manual,
        });
        g.occurrences += 1;
        g.next_start_ms = g.next_start_ms.min(o.start_ms);
    }
    let mut v: Vec<EventGroup> = map.into_values().collect();
    v.sort_by_key(|g| (section_of(g.kind), g.next_start_ms));
    v
}

/// Applique les interrupteurs (« Enregistrer les modifications »).
pub fn apply_selection(state: &mut CalendarState, selection: &[(String, bool)]) {
    for (k, on) in selection {
        if *on {
            state.deselected_groups.remove(k);
        } else {
            state.deselected_groups.insert(k.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono_tz::Europe::Paris;

    fn occ(key: &str, series: Option<&str>, start: i64, end: i64, join: bool) -> Occurrence {
        Occurrence {
            event_key: key.into(),
            series_key: series.map(str::to_string),
            title: key.into(),
            start_ms: start,
            end_ms: end,
            all_day: false,
            attendees_count: 0,
            my_response: "accepted".into(),
            location: None,
            join_url: join.then(|| "https://meet.google.com/abc".into()),
            kind: EventKind::Other,
            source: SourceKind::Google,
            course_id: None,
        }
    }

    #[test]
    fn upcoming_labels_and_actions() {
        let now = 1_794_000_000_000; // nov. 2026
        let mut st = CalendarState::default();
        let a = occ("a", None, now - 10 * MINUTE_MS, now + 30 * MINUTE_MS, true);
        let b = occ("b", Some("s"), now + 10 * MINUTE_MS, now + 40 * MINUTE_MS, false);
        let c = occ("c", None, now + 3 * 3_600_000, now + 4 * 3_600_000, false);
        let d = occ("d", None, now - 3 * 3_600_000, now - 2 * 3_600_000, false);
        st.created_notes.insert("c".into(), "note-c".into());
        let list = upcoming(&st, &[d, a, b.clone(), c], now, 10);
        assert_eq!(list.iter().map(|i| (i.occurrence.event_key.as_str(), i.timing)).collect::<Vec<_>>(), [("a", Timing::HappeningNow), ("b", Timing::StartingSoon), ("c", Timing::Later)]);
        assert_eq!(list[0].action, PrimaryAction::Record);
        assert!(list[0].can_join);
        assert_eq!(list[1].action, PrimaryAction::StartNote);
        assert_eq!(list[2].action, PrimaryAction::OpenNote { note_id: "note-c".into() });
        apply_selection(&mut st, &[("s".into(), false)]);
        assert_eq!(upcoming(&st, std::slice::from_ref(&b), now, 10).len(), 0);
        let gs = groups(&st, &[b], now);
        assert!(!gs[0].selected);
    }

    #[test]
    fn manual_form_and_day_view() {
        let now = crate::rrule::parse_ics_datetime("20261113T080000Z").unwrap().0.and_utc().timestamp_millis(); // vendredi
        let today = local_date(now, Paris);
        let mut f = ManualEventForm { name: "  ".into(), repeats: true, days: vec![], ..Default::default() };
        assert_eq!(f.validate(), Err(FormError::MissingName));
        f.name = "Chimie".into();
        assert_eq!(f.validate(), Err(FormError::MissingTime));
        f.time = crate::time::parse_hhmm("10:00");
        assert_eq!(f.validate(), Err(FormError::MissingDateOrDays));
        f.days = Frequency::Weekdays.days();
        let e = f.to_event_at(Paris, "1", Persona::Student, today).unwrap();
        assert_eq!(e.uid, "manual-1");
        assert_eq!(e.kind, Some(EventKind::Course));
        let mut st = CalendarState { manual_events: vec![e], ..Default::default() };
        let occs = st.occurrences(&[], now, now + 7 * 86_400_000, Paris);
        assert_eq!(occs.len(), 5);
        let v = day_view(&st, &occs, now, Paris, 0);
        assert_eq!(v.label, nb_i18n::tr("day-today"));
        assert_eq!(v.items.len(), 1);
        assert_eq!(v.items[0].timing, Timing::Later);
        let v3 = day_view(&st, &occs, now, Paris, 1);
        assert!(v3.items.is_empty());
        assert_eq!(v3.label, nb_i18n::tr("day-tomorrow"));
        st.series_notify.insert("manual:manual-1".into(), false);
        assert!(!st.notify_enabled(&occs[0]));
        let back = CalendarState::from_bytes(&st.to_bytes());
        assert_eq!(back, st);
    }
}

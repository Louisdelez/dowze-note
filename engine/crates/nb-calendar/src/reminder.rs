//! Carte de rappel avant une réunion (écran 46 §4.4, `captureSchedule`) : « {{titre}} commence —
//! Enregistrer · Rejoindre · Ouvrir / démarrer une note ».
//!
//! Calendrier de déclenchement :
//! * apparition **60 s** avant le début (ou tout de suite si l'on est déjà dans la fenêtre) ;
//! * disparition **3 min** après le début, plafonnée à la fin de la réunion ; affichage minimal
//!   **10 s** ; au-delà de 3 min après le début, plus de carte (pas de carte en retard au
//!   lancement) ;
//! * « Ignorer » plus de **15 s** avant le début : la carte revient à l'heure de début ;
//! * « Ne plus me prévenir » coupe les cartes **pour la série** ;
//! * collisions : réponse (acceptée = sans réponse > provisoire), puis taille de la réunion
//!   (participants), puis heure de début ; une seule carte à l'écran, la carte affichée reste
//!   tant qu'elle est valide.
//!
//! Le planificateur est pur : la coquille appelle [`ReminderScheduler::plan`] à chaque réveil
//! (`next_wake_ms`) ou changement de la liste, et affiche la carte rendue.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::agenda::CalendarState;
use crate::model::{Occurrence, Response};
use crate::time::MINUTE_MS;

/// Apparition avant le début.
pub const LEAD_MS: i64 = 60_000;
/// Disparition après le début.
pub const VISIBLE_AFTER_START_MS: i64 = 180_000;
/// Affichage minimal.
pub const MIN_DISPLAY_MS: i64 = 10_000;
/// Une carte ignorée plus tôt que ce délai avant le début revient au début.
pub const DISMISS_RETURN_THRESHOLD_MS: i64 = 15_000;
/// Durée de l'animation de sortie (coquille).
pub const EXIT_ANIMATION_MS: i64 = 200;

/// Motif de « Ne plus me prévenir ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MuteReason {
    /// « Je ne peux pas enregistrer ».
    CantRecord,
    /// « Je n'ai pas besoin de notes ».
    NoNotesNeeded,
}

/// Action principale de la carte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CardNote {
    /// Une note existe déjà pour l'événement.
    Open { note_id: String },
    /// Une note sera créée (dossier de la série au besoin).
    Create,
}

/// Carte à afficher.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderCard {
    pub event_key: String,
    pub series_key: Option<String>,
    /// « {titre} commence » (`calendar-reminder-title`), ou `calendar-reminder-title-untitled`.
    pub title: String,
    pub event_title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    /// Minutes avant le début (0 = commence maintenant, négatif = commencé).
    pub minutes_until_start: i64,
    /// « Rejoindre la réunion » (et ouvert aussi par « Enregistrer »).
    pub join_url: Option<String>,
    pub note: CardNote,
    /// Rappel de consentement à afficher (`recordingConsentCardNotice`), et modale au premier
    /// enregistrement.
    pub needs_consent_modal: bool,
    /// Heure de disparition prévue.
    pub hide_at_ms: i64,
}

/// Résultat d'une planification.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderPlan {
    pub card: Option<ReminderCard>,
    /// Prochain instant où le résultat peut changer (réveil de la coquille).
    pub next_wake_ms: Option<i64>,
}

/// Ce que fait « Enregistrer » : la coquille ouvre ou crée la note (voir
/// [`crate::notes::plan_note_for_event`]), démarre l'enregistrement et ouvre le lien.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordIntent {
    pub event_key: String,
    pub note: CardNote,
    pub start_recording: bool,
    pub open_url: Option<String>,
}

/// État de session du planificateur (non persisté, sauf le consentement qui vit dans
/// [`CalendarState`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderScheduler {
    /// Carte ignorée : instant du clic.
    dismissed: BTreeMap<String, i64>,
    /// Carte traitée (enregistrement ou note) : plus de carte pour cette occurrence.
    acted: BTreeSet<String>,
    /// Première apparition.
    shown_at: BTreeMap<String, i64>,
    /// Carte à l'écran.
    current: Option<String>,
}

fn rsvp_rank(r: Response) -> u8 {
    match r {
        Response::Accepted | Response::None | Response::NeedsAction => 0,
        Response::Tentative => 1,
        Response::Declined => 2,
    }
}

struct Window {
    from: i64,
    to: i64,
}

impl ReminderScheduler {
    fn window(&self, o: &Occurrence) -> Option<Window> {
        let base_to = (o.start_ms + VISIBLE_AFTER_START_MS).min(o.end_ms.max(o.start_ms));
        let (from, mut to) = match self.dismissed.get(&o.event_key) {
            // Ignorée tôt : revient au début, pour au moins l'affichage minimal.
            Some(d) if *d < o.start_ms - DISMISS_RETURN_THRESHOLD_MS => (o.start_ms, base_to.max(o.start_ms + MIN_DISPLAY_MS)),
            Some(_) => return None,
            None => (o.start_ms - LEAD_MS, base_to),
        };
        if let Some(shown) = self.shown_at.get(&o.event_key) {
            if *shown >= from {
                to = to.max(shown + MIN_DISPLAY_MS);
            }
        }
        (to > from).then_some(Window { from, to })
    }

    fn eligible(state: &CalendarState, o: &Occurrence) -> bool {
        !o.all_day && state.is_followed(o) && state.notify_enabled(o) && o.response() != Response::Declined
    }

    /// Carte à afficher à `now` et prochain réveil.
    pub fn plan(&mut self, state: &CalendarState, occs: &[Occurrence], now: i64) -> ReminderPlan {
        let mut next: Option<i64> = None;
        let mut bump = |t: i64| {
            if t > now {
                next = Some(next.map_or(t, |n: i64| n.min(t)));
            }
        };
        let mut active: Vec<(&Occurrence, i64)> = Vec::new();
        for o in occs.iter().filter(|o| Self::eligible(state, o) && !self.acted.contains(&o.event_key)) {
            let Some(w) = self.window(o) else { continue };
            if w.from <= now && now < w.to {
                active.push((o, w.to));
                bump(w.to);
            } else if w.from > now {
                bump(w.from);
            }
        }
        // La carte affichée reste tant qu'elle est valide.
        let chosen = match self.current.as_ref().and_then(|c| active.iter().find(|(o, _)| &o.event_key == c)) {
            Some(x) => Some(*x),
            None => active.iter().min_by_key(|(o, _)| (rsvp_rank(o.response()), std::cmp::Reverse(o.attendees_count), o.start_ms, o.event_key.clone())).copied(),
        };
        let card = chosen.map(|(o, hide)| {
            self.shown_at.entry(o.event_key.clone()).or_insert(now);
            self.current = Some(o.event_key.clone());
            let t = o.title.trim();
            ReminderCard {
                event_key: o.event_key.clone(),
                series_key: o.series_key.clone(),
                title: if t.is_empty() { nb_i18n::tr("calendar-reminder-title-untitled") } else { nb_i18n::tr_args("calendar-reminder-title", &[("title", t.into())]) },
                event_title: o.title.clone(),
                start_ms: o.start_ms,
                end_ms: o.end_ms,
                minutes_until_start: (o.start_ms - now + MINUTE_MS - 1).div_euclid(MINUTE_MS),
                join_url: o.join_url.clone(),
                note: match state.note_for(&o.event_key) {
                    Some(n) => CardNote::Open { note_id: n.to_string() },
                    None => CardNote::Create,
                },
                needs_consent_modal: !state.recording_consent_given,
                hide_at_ms: hide,
            }
        });
        if card.is_none() {
            self.current = None;
        }
        ReminderPlan { card, next_wake_ms: next }
    }

    /// « Ignorer » (x).
    pub fn dismiss(&mut self, event_key: &str, now: i64) {
        self.dismissed.insert(event_key.to_string(), now);
        if self.current.as_deref() == Some(event_key) {
            self.current = None;
        }
    }

    /// « Enregistrer » : plus de carte pour cette occurrence ; renvoie ce que la coquille doit
    /// faire. Le consentement est noté dans l'état persisté.
    pub fn record(&mut self, state: &mut CalendarState, card: &ReminderCard) -> RecordIntent {
        self.acted.insert(card.event_key.clone());
        self.current = None;
        state.recording_consent_given = true;
        RecordIntent { event_key: card.event_key.clone(), note: card.note.clone(), start_recording: true, open_url: card.join_url.clone() }
    }

    /// « Rejoindre la réunion » sans enregistrer : la carte se ferme.
    pub fn join(&mut self, event_key: &str) -> bool {
        self.acted.insert(event_key.to_string());
        self.current = None;
        true
    }

    /// « Ne plus me prévenir parce que… » : coupe la série.
    pub fn mute_series(&mut self, state: &mut CalendarState, card: &ReminderCard, _reason: MuteReason) {
        let key = card.series_key.clone().unwrap_or_else(|| card.event_key.clone());
        state.series_notify.insert(key, false);
        self.current = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EventKind, SourceKind};

    fn occ(key: &str, start: i64, dur_min: i64, attendees: u32, resp: &str) -> Occurrence {
        Occurrence {
            event_key: key.into(),
            series_key: Some(format!("s-{key}")),
            title: format!("Réunion {key}"),
            start_ms: start,
            end_ms: start + dur_min * MINUTE_MS,
            all_day: false,
            attendees_count: attendees,
            my_response: resp.into(),
            location: None,
            join_url: Some("https://teams.microsoft.com/l/x".into()),
            kind: EventKind::Meeting,
            source: SourceKind::Microsoft,
            course_id: None,
        }
    }

    #[test]
    fn timeline() {
        let st = CalendarState::default();
        let mut s = ReminderScheduler::default();
        let t0 = 1_000_000_000_000;
        let o = occ("a", t0, 30, 3, "accepted");
        let occs = [o];
        // 2 min avant : rien, réveil à t0 - 60 s.
        let p = s.plan(&st, &occs, t0 - 120_000);
        assert!(p.card.is_none());
        assert_eq!(p.next_wake_ms, Some(t0 - LEAD_MS));
        // 60 s avant : carte « commence dans 1 min ».
        let p = s.plan(&st, &occs, t0 - LEAD_MS);
        let c = p.card.unwrap();
        assert_eq!(c.minutes_until_start, 1);
        assert_eq!(c.title, nb_i18n::tr_args("calendar-reminder-title", &[("title", "Réunion a".into())]));
        assert_eq!(c.hide_at_ms, t0 + VISIBLE_AFTER_START_MS);
        assert!(c.needs_consent_modal);
        // Après 3 min : plus de carte.
        assert!(s.plan(&st, &occs, t0 + VISIBLE_AFTER_START_MS).card.is_none());
        // Lancement tardif : pas de carte en retard.
        let mut fresh = ReminderScheduler::default();
        assert!(fresh.plan(&st, &occs, t0 + 4 * MINUTE_MS).card.is_none());
    }

    #[test]
    fn dismiss_early_comes_back_at_start_and_min_display() {
        let st = CalendarState::default();
        let mut s = ReminderScheduler::default();
        let t0 = 1_000_000_000_000;
        // Réunion de 5 s : la carte reste au moins 10 s.
        let short = [occ("b", t0, 0, 2, "accepted")];
        let p = s.plan(&st, &short, t0 - 1000);
        assert!(p.card.is_some());
        assert!(s.plan(&st, &short, t0 + 8000).card.is_some());
        let occs = [occ("a", t0, 30, 2, "accepted")];
        let mut s = ReminderScheduler::default();
        s.plan(&st, &occs, t0 - 50_000);
        s.dismiss("a", t0 - 50_000);
        let p = s.plan(&st, &occs, t0 - 40_000);
        assert!(p.card.is_none());
        assert_eq!(p.next_wake_ms, Some(t0));
        assert!(s.plan(&st, &occs, t0).card.is_some());
        // Ignorée moins de 15 s avant le début : ne revient pas.
        let mut s2 = ReminderScheduler::default();
        s2.dismiss("a", t0 - 5_000);
        assert!(s2.plan(&st, &occs, t0 + 1000).card.is_none());
    }

    #[test]
    fn collisions_mute_and_record() {
        let mut st = CalendarState::default();
        let mut s = ReminderScheduler::default();
        let t0 = 1_000_000_000_000;
        let occs = [occ("small", t0, 30, 2, "accepted"), occ("big", t0, 30, 12, "accepted"), occ("tent", t0, 30, 50, "tentative"), occ("no", t0, 30, 80, "declined")];
        let c = s.plan(&st, &occs, t0 - 30_000).card.unwrap();
        assert_eq!(c.event_key, "big");
        s.mute_series(&mut st, &c, MuteReason::NoNotesNeeded);
        let c = s.plan(&st, &occs, t0 - 20_000).card.unwrap();
        assert_eq!(c.event_key, "small");
        let intent = s.record(&mut st, &c);
        assert!(intent.start_recording);
        assert_eq!(intent.open_url.as_deref(), Some("https://teams.microsoft.com/l/x"));
        assert!(st.recording_consent_given);
        let c = s.plan(&st, &occs, t0 - 10_000).card.unwrap();
        assert_eq!(c.event_key, "tent");
        assert!(!c.needs_consent_modal);
    }
}

//! Dossiers et notes depuis le calendrier (écran 49 §7 : « Démarrer une note pour un événement
//! crée (une fois) un dossier par série et une note par événement »).
//!
//! Règles de nommage (question ouverte n°4 de l'écran 49, tranchées ici) :
//! * **dossier d'une série** : titre de la série, espaces normalisés, 100 caractères au plus ;
//!   à défaut « Nouveau cours » (cours, `syllabusFallbackCourseName`), « Réunion » (réunion,
//!   `meetingNoteFallbackTitle`) ou « Événement » ;
//! * **dossier d'un cours** : nom du cours (couleur de sa pastille) ; les examens et échéances
//!   d'un cours vont dans le dossier du cours ;
//! * **note d'une occurrence récurrente** : « {titre} — {j mmm aaaa} » (date locale du début),
//!   pour distinguer les séances dans le dossier ;
//! * **note d'un événement ponctuel** : « {titre} », ou « Réunion » s'il est vide ;
//! * une réunion reçoit l'en-tête « Actions à faire issues du {date} »
//!   (`calendarActionItemsFromDate`).
//!
//! Le planificateur ne touche pas à la bibliothèque : `nb-app` exécute le plan puis appelle
//! [`commit`] avec les identifiants créés.

use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::agenda::CalendarState;
use crate::model::{Course, EventKind, Occurrence};
use crate::time::{local_date, long_date};

/// Longueur maximale d'un titre de dossier ou de note.
pub const TITLE_MAX: usize = 100;

/// Étape « dossier » d'un plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FolderStep {
    /// Note non classée (événement ponctuel sans cours).
    None,
    /// Dossier déjà créé pour la série ou le cours.
    Existing { folder_id: String },
    /// Dossier à créer ; `key` : série ou cours (`createdFolderIds`).
    Create { key: String, title: String, color: Option<u32> },
}

/// Plan « nouvelle note pour cet événement ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotePlan {
    pub event_key: String,
    /// Note déjà créée : l'ouvrir au lieu d'en créer une.
    pub existing_note: Option<String>,
    pub folder: FolderStep,
    pub title: String,
    /// En-tête d'actions pour une réunion.
    pub action_items_heading: Option<String>,
}

/// Normalise un titre (espaces, longueur).
pub fn clean_title(s: &str) -> String {
    let t: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    t.chars().take(TITLE_MAX).collect()
}

/// Titre par défaut selon la catégorie (langue globale).
pub fn fallback_title(kind: EventKind) -> String {
    nb_i18n::tr(match kind {
        EventKind::Course => "calendar-new-course",
        EventKind::Meeting => "calendar-meeting",
        _ => "calendar-event",
    })
}

/// Titre du dossier d'une série.
pub fn folder_title(series_title: &str, kind: EventKind) -> String {
    let t = clean_title(series_title);
    if t.is_empty() {
        fallback_title(kind)
    } else {
        t
    }
}

/// Titre de la note d'une occurrence.
pub fn note_title(o: &Occurrence, tz: Tz) -> String {
    let t = clean_title(&o.title);
    let base = if t.is_empty() { if o.is_meeting() { fallback_title(EventKind::Meeting) } else { fallback_title(o.kind) } } else { t };
    if o.series_key.is_some() {
        let full = nb_i18n::tr_args("calendar-note-title-dated", &[("title", base.into()), ("date", long_date(local_date(o.start_ms, tz)).into())]);
        full.chars().take(TITLE_MAX).collect()
    } else {
        base
    }
}

/// Plan du dossier d'un cours.
pub fn plan_course_folder(state: &CalendarState, course: &Course) -> FolderStep {
    match state.created_folders.get(&course.id) {
        Some(f) => FolderStep::Existing { folder_id: f.clone() },
        None => FolderStep::Create { key: course.id.clone(), title: folder_title(&course.name, EventKind::Course), color: Some(course.color) },
    }
}

/// Plan « nouvelle note pour cet événement ».
pub fn plan_note_for_event(state: &CalendarState, o: &Occurrence, tz: Tz) -> NotePlan {
    let folder = if let Some(course) = o.course_id.as_ref().and_then(|c| state.courses.iter().find(|x| &x.id == c)) {
        plan_course_folder(state, course)
    } else if let Some(series) = &o.series_key {
        match state.created_folders.get(series) {
            Some(f) => FolderStep::Existing { folder_id: f.clone() },
            None => FolderStep::Create { key: series.clone(), title: folder_title(&o.title, o.kind), color: None },
        }
    } else {
        FolderStep::None
    };
    NotePlan {
        event_key: o.event_key.clone(),
        existing_note: state.note_for(&o.event_key).map(str::to_string),
        folder,
        title: note_title(o, tz),
        action_items_heading: o.is_meeting().then(|| nb_i18n::tr_args("calendar-action-items-from", &[("date", long_date(local_date(o.start_ms, tz)).into())])),
    }
}

/// Enregistre le résultat d'un plan exécuté (`createdFolderIds`, `createdNoteIds`).
pub fn commit(state: &mut CalendarState, plan: &NotePlan, created_folder: Option<&str>, note_id: &str) {
    if let (FolderStep::Create { key, .. }, Some(f)) = (&plan.folder, created_folder) {
        state.created_folders.insert(key.clone(), f.to_string());
    }
    state.created_notes.insert(plan.event_key.clone(), note_id.to_string());
}

/// Oublie un dossier supprimé par l'utilisateur (il sera recréé à la prochaine note).
pub fn forget_folder(state: &mut CalendarState, folder_id: &str) {
    state.created_folders.retain(|_, f| f != folder_id);
}

/// Oublie une note supprimée.
pub fn forget_note(state: &mut CalendarState, note_id: &str) {
    state.created_notes.retain(|_, n| n != note_id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SourceKind;
    use chrono_tz::Europe::Paris;

    fn occ(key: &str, series: Option<&str>, title: &str, kind: EventKind) -> Occurrence {
        Occurrence {
            event_key: key.into(),
            series_key: series.map(str::to_string),
            title: title.into(),
            start_ms: 1_793_779_200_000, // 4 nov. 2026 07:00 UTC
            end_ms: 1_793_782_800_000,
            all_day: false,
            attendees_count: 0,
            my_response: "none".into(),
            location: None,
            join_url: None,
            kind,
            source: SourceKind::Google,
            course_id: None,
        }
    }

    #[test]
    fn folder_once_per_series_and_note_names() {
        let mut st = CalendarState::default();
        let a = occ("google:c@1", Some("google:c"), "  Chimie   organique ", EventKind::Course);
        let p = plan_note_for_event(&st, &a, Paris);
        assert_eq!(p.folder, FolderStep::Create { key: "google:c".into(), title: "Chimie organique".into(), color: None });
        let nov4 = crate::time::long_date(chrono::NaiveDate::from_ymd_opt(2026, 11, 4).unwrap());
        assert_eq!(p.title, nb_i18n::tr_args("calendar-note-title-dated", &[("title", "Chimie organique".into()), ("date", nov4.as_str().into())]));
        assert_eq!(p.action_items_heading, None);
        commit(&mut st, &p, Some("F1"), "N1");
        let b = occ("google:c@2", Some("google:c"), "Chimie organique", EventKind::Course);
        let p2 = plan_note_for_event(&st, &b, Paris);
        assert_eq!(p2.folder, FolderStep::Existing { folder_id: "F1".into() });
        assert_eq!(plan_note_for_event(&st, &a, Paris).existing_note.as_deref(), Some("N1"));
        let single = occ("microsoft:x", None, "", EventKind::Meeting);
        let p3 = plan_note_for_event(&st, &single, Paris);
        assert_eq!((p3.folder, p3.title), (FolderStep::None, fallback_title(EventKind::Meeting)));
        assert_eq!(p3.action_items_heading, Some(nb_i18n::tr_args("calendar-action-items-from", &[("date", nov4.as_str().into())])));
        forget_folder(&mut st, "F1");
        assert!(matches!(plan_note_for_event(&st, &b, Paris).folder, FolderStep::Create { .. }));
    }

    #[test]
    fn exam_goes_to_course_folder() {
        let mut st = CalendarState::default();
        st.courses.push(Course { id: "course-1".into(), name: "CHIM 101".into(), color: 0xff, meeting_time_line: None, series_key: None, source: SourceKind::Syllabus, created_ms: 0 });
        let mut e = occ("syllabus:exam", None, "Partiel", EventKind::Exam);
        e.course_id = Some("course-1".into());
        let p = plan_note_for_event(&st, &e, Paris);
        assert_eq!(p.folder, FolderStep::Create { key: "course-1".into(), title: "CHIM 101".into(), color: Some(0xff) });
        assert_eq!(p.title, "Partiel");
    }
}

//! Contenu du menu de l'icône, titre (macOS) et info-bulle (Windows) : logique pure, testée
//! sans OS. Règles de la spec 46 §4.3.

use crate::update::UpdateStatus;

/// Action demandée depuis l'icône.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayAction {
    /// Clic sur l'icône elle-même quand elle n'ouvre pas de menu (Linux : activation
    /// primaire de l'élément StatusNotifier). Usage conseillé : comme `OpenApp`.
    IconActivated,
    /// « Ouvrir Dowze Note ».
    OpenApp,
    /// « Nouvelle note ».
    NewNote,
    /// « Démarrer l'enregistrement » (nouvelle note avec enregistrement).
    StartRecording,
    /// « Arrêter l'enregistrement ».
    StopRecording,
    /// « Nouvelle fenêtre » (si [`TrayState::show_new_window`]).
    NewWindow,
    /// Une réunion de la liste (id donné par l'app dans [`Meeting::id`]).
    OpenMeeting(String),
    /// « Réglages… ».
    Settings,
    /// « Rechercher des mises à jour » / « Dowze Note est à jour » (revérifier).
    CheckForUpdates,
    /// « Redémarrer pour mettre à jour ».
    RestartToUpdate,
    /// « Quitter » : avec l'icône active, ferme les fenêtres mais laisse tourner l'app
    /// (calendrier, synchro) — spec 46 §4.1.
    Quit,
    /// « Options de fermeture ▸ Quitter complètement » : arrête le processus.
    QuitCompletely,
}

const ID_PREFIX: &str = "dowzeNote.tray.";
const MEETING_PREFIX: &str = "dowzeNote.tray.meeting:";

impl TrayAction {
    /// Identifiant de l'élément de menu natif.
    pub fn menu_id(&self) -> String {
        let s = match self {
            TrayAction::OpenMeeting(id) => return format!("{MEETING_PREFIX}{id}"),
            TrayAction::IconActivated => "icon",
            TrayAction::OpenApp => "open",
            TrayAction::NewNote => "new-note",
            TrayAction::StartRecording => "record-start",
            TrayAction::StopRecording => "record-stop",
            TrayAction::NewWindow => "new-window",
            TrayAction::Settings => "settings",
            TrayAction::CheckForUpdates => "update-check",
            TrayAction::RestartToUpdate => "update-restart",
            TrayAction::Quit => "quit",
            TrayAction::QuitCompletely => "quit-completely",
        };
        format!("{ID_PREFIX}{s}")
    }

    /// Inverse de [`TrayAction::menu_id`].
    pub fn from_menu_id(id: &str) -> Option<TrayAction> {
        if let Some(m) = id.strip_prefix(MEETING_PREFIX) {
            return Some(TrayAction::OpenMeeting(m.to_string()));
        }
        Some(match id.strip_prefix(ID_PREFIX)? {
            "icon" => TrayAction::IconActivated,
            "open" => TrayAction::OpenApp,
            "new-note" => TrayAction::NewNote,
            "record-start" => TrayAction::StartRecording,
            "record-stop" => TrayAction::StopRecording,
            "new-window" => TrayAction::NewWindow,
            "settings" => TrayAction::Settings,
            "update-check" => TrayAction::CheckForUpdates,
            "update-restart" => TrayAction::RestartToUpdate,
            "quit" => TrayAction::Quit,
            "quit-completely" => TrayAction::QuitCompletely,
            _ => return None,
        })
    }
}

/// Réunion du jour, fournie par l'app (calendrier, phase 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meeting {
    /// Identifiant rendu dans [`TrayAction::OpenMeeting`].
    pub id: String,
    /// Titre (vide → « (Sans titre) »).
    pub title: String,
    /// Début, secondes Unix.
    pub start_unix: i64,
    /// Fin, secondes Unix.
    pub end_unix: i64,
    /// Plage horaire déjà formatée à l'heure locale par l'app (« 10:00 – 10:45 »).
    pub time_range: String,
}

/// État affiché par l'icône. L'app le redonne à chaque changement **et toutes les 30 s**
/// (comptes à rebours) ; le menu natif n'est reconstruit que si son contenu change.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TrayState {
    /// Un enregistrement tourne (Démarrer ↔ Arrêter).
    pub recording: bool,
    /// Réunions d'aujourd'hui (l'ordre n'importe pas ; les réunions terminées sont ignorées).
    pub meetings: Vec<Meeting>,
    /// État des mises à jour (élément de menu correspondant).
    pub update: UpdateStatus,
    /// Afficher « Nouvelle fenêtre ».
    pub show_new_window: bool,
}

/// Libellés (français par défaut ; l'app passe sa traduction). `{}` est remplacé par la
/// valeur.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct TrayLabels {
    pub app_name: String,
    pub starts_in: String,
    pub remaining: String,
    pub title_starts_in: String,
    pub title_remaining: String,
    pub today: String,
    pub untitled: String,
    pub open_app: String,
    pub new_note: String,
    pub start_recording: String,
    pub stop_recording: String,
    pub new_window: String,
    pub settings: String,
    pub check_updates: String,
    pub checking_updates: String,
    pub downloading_update: String,
    pub restart_to_update: String,
    pub up_to_date: String,
    pub quit: String,
    pub quit_options: String,
    pub quit_completely: String,
    pub minutes: String,
    pub hours: String,
    pub hours_minutes: String,
}

impl Default for TrayLabels {
    fn default() -> Self {
        let s = |x: &str| x.to_string();
        TrayLabels {
            app_name: s("Dowze Note"),
            starts_in: s("Commence dans {}"),
            remaining: s("{} restantes"),
            title_starts_in: s("dans {}"),
            title_remaining: s("{} restantes"),
            today: s("Aujourd'hui"),
            untitled: s("(Sans titre)"),
            open_app: s("Ouvrir Dowze Note"),
            new_note: s("Nouvelle note"),
            start_recording: s("Démarrer l'enregistrement"),
            stop_recording: s("Arrêter l'enregistrement"),
            new_window: s("Nouvelle fenêtre"),
            settings: s("Réglages…"),
            check_updates: s("Rechercher des mises à jour"),
            checking_updates: s("Recherche de mises à jour…"),
            downloading_update: s("Téléchargement de la mise à jour…"),
            restart_to_update: s("Redémarrer pour mettre à jour"),
            up_to_date: s("Dowze Note est à jour"),
            quit: s("Quitter"),
            quit_options: s("Options de fermeture"),
            quit_completely: s("Quitter complètement"),
            minutes: s("{} min"),
            hours: s("{} h"),
            hours_minutes: s("{} h {}"),
        }
    }
}

fn fill(template: &str, value: &str) -> String {
    template.replacen("{}", value, 1)
}

/// Élément du menu (indépendant de la plateforme).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuEntry {
    /// Élément cliquable (`action` présent) ou texte grisé (`None`).
    Item {
        /// Libellé.
        label: String,
        /// Action, ou `None` pour un libellé désactivé.
        action: Option<TrayAction>,
    },
    /// Séparateur.
    Separator,
    /// Sous-menu.
    Submenu {
        /// Libellé.
        label: String,
        /// Contenu.
        items: Vec<MenuEntry>,
    },
}

fn item(label: &str, action: TrayAction) -> MenuEntry {
    MenuEntry::Item { label: label.to_string(), action: Some(action) }
}

fn text(label: String) -> MenuEntry {
    MenuEntry::Item { label, action: None }
}

/// Minutes entières restantes, arrondies au supérieur, au moins 1.
pub fn minutes_until(now_unix: i64, target_unix: i64) -> i64 {
    let secs = (target_unix - now_unix).max(0);
    ((secs + 59) / 60).max(1)
}

/// « 45 min », « 2 h », « 1 h 5 ».
pub fn format_duration(minutes: i64, labels: &TrayLabels) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    match (h, m) {
        (0, m) => fill(&labels.minutes, &m.to_string()),
        (h, 0) => fill(&labels.hours, &h.to_string()),
        (h, m) => fill(&fill(&labels.hours_minutes, &h.to_string()), &m.to_string()),
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max).collect::<String>().trim_end().to_string();
        t.push('…');
        t
    }
}

/// Réunions pas encore terminées, triées par début.
fn remaining(meetings: &[Meeting], now: i64) -> Vec<&Meeting> {
    let mut v: Vec<&Meeting> = meetings.iter().filter(|m| m.end_unix > now).collect();
    v.sort_by_key(|m| (m.start_unix, m.end_unix));
    v
}

fn title_or_untitled<'a>(m: &'a Meeting, labels: &'a TrayLabels) -> &'a str {
    if m.title.trim().is_empty() {
        &labels.untitled
    } else {
        m.title.trim()
    }
}

/// Délai de la prochaine réunion : « Commence dans 21 min » / « 49 min restantes ».
fn next_delay(m: &Meeting, now: i64, labels: &TrayLabels, in_title: bool) -> String {
    if m.start_unix <= now {
        let d = format_duration(minutes_until(now, m.end_unix), labels);
        fill(if in_title { &labels.title_remaining } else { &labels.remaining }, &d)
    } else {
        let d = format_duration(minutes_until(now, m.start_unix), labels);
        fill(if in_title { &labels.title_starts_in } else { &labels.starts_in }, &d)
    }
}

/// Titre à côté de l'icône (macOS) : nom de la prochaine réunion tronqué à 13 caractères
/// (11 si elle est en cours) + « • dans 21 min » / « • 49 min restantes ». `None` s'il ne
/// reste rien aujourd'hui (icône seule).
pub fn tray_title(state: &TrayState, labels: &TrayLabels, now_unix: i64) -> Option<String> {
    let next = *remaining(&state.meetings, now_unix).first()?;
    let max = if next.start_unix <= now_unix { 11 } else { 13 };
    Some(format!(
        "{} • {}",
        truncate_chars(title_or_untitled(next, labels), max),
        next_delay(next, now_unix, labels, true)
    ))
}

/// Info-bulle (Windows, Linux) : « Dowze Note • titre • délai » ou « Dowze Note ».
pub fn tooltip(state: &TrayState, labels: &TrayLabels, now_unix: i64) -> String {
    match remaining(&state.meetings, now_unix).first() {
        Some(next) => format!(
            "{} • {} • {}",
            labels.app_name,
            title_or_untitled(next, labels),
            next_delay(next, now_unix, labels, true)
        ),
        None => labels.app_name.clone(),
    }
}

fn update_entry(status: &UpdateStatus, labels: &TrayLabels) -> Option<MenuEntry> {
    Some(match status {
        UpdateStatus::NotInstalled(_) | UpdateStatus::Disabled => return None,
        UpdateStatus::Idle | UpdateStatus::Failed(_) => item(&labels.check_updates, TrayAction::CheckForUpdates),
        UpdateStatus::Checking => text(labels.checking_updates.clone()),
        UpdateStatus::Downloading { .. } => text(labels.downloading_update.clone()),
        UpdateStatus::Ready { .. } => item(&labels.restart_to_update, TrayAction::RestartToUpdate),
        UpdateStatus::UpToDate => item(&labels.up_to_date, TrayAction::CheckForUpdates),
    })
}

/// Menu complet (spec 46 §4.3) :
/// `[délai + prochaine réunion] ─ [Aujourd'hui + autres réunions] ─ Ouvrir Dowze Note · Nouvelle
/// note · Démarrer/Arrêter l'enregistrement · (Nouvelle fenêtre) · Réglages · (mise à jour)
/// ─ Quitter · Options de fermeture ▸ Quitter complètement`.
pub fn build_menu(state: &TrayState, labels: &TrayLabels, now_unix: i64) -> Vec<MenuEntry> {
    let mut menu = Vec::new();
    let meetings = remaining(&state.meetings, now_unix);
    if let Some((next, others)) = meetings.split_first() {
        menu.push(text(next_delay(next, now_unix, labels, false)));
        menu.push(meeting_entry(next, labels));
        menu.push(MenuEntry::Separator);
        if !others.is_empty() {
            menu.push(text(labels.today.clone()));
            menu.extend(others.iter().map(|m| meeting_entry(m, labels)));
            menu.push(MenuEntry::Separator);
        }
    }
    menu.push(item(&labels.open_app, TrayAction::OpenApp));
    menu.push(item(&labels.new_note, TrayAction::NewNote));
    menu.push(if state.recording {
        item(&labels.stop_recording, TrayAction::StopRecording)
    } else {
        item(&labels.start_recording, TrayAction::StartRecording)
    });
    if state.show_new_window {
        menu.push(item(&labels.new_window, TrayAction::NewWindow));
    }
    menu.push(item(&labels.settings, TrayAction::Settings));
    menu.extend(update_entry(&state.update, labels));
    menu.push(MenuEntry::Separator);
    menu.push(item(&labels.quit, TrayAction::Quit));
    menu.push(MenuEntry::Submenu {
        label: labels.quit_options.clone(),
        items: vec![item(&labels.quit_completely, TrayAction::QuitCompletely)],
    });
    menu
}

fn meeting_entry(m: &Meeting, labels: &TrayLabels) -> MenuEntry {
    let title = title_or_untitled(m, labels);
    let label = if m.time_range.is_empty() { title.to_string() } else { format!("{title}   {}", m.time_range) };
    item(&label, TrayAction::OpenMeeting(m.id.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn meeting(id: &str, title: &str, start_min: i64, end_min: i64) -> Meeting {
        Meeting {
            id: id.into(),
            title: title.into(),
            start_unix: NOW + start_min * 60,
            end_unix: NOW + end_min * 60,
            time_range: "10:00 – 10:45".into(),
        }
    }

    #[test]
    fn ids_roundtrip() {
        let all = [
            TrayAction::IconActivated,
            TrayAction::OpenApp,
            TrayAction::NewNote,
            TrayAction::StartRecording,
            TrayAction::StopRecording,
            TrayAction::NewWindow,
            TrayAction::OpenMeeting("abc:def".into()),
            TrayAction::Settings,
            TrayAction::CheckForUpdates,
            TrayAction::RestartToUpdate,
            TrayAction::Quit,
            TrayAction::QuitCompletely,
        ];
        for a in all {
            assert_eq!(TrayAction::from_menu_id(&a.menu_id()), Some(a));
        }
        assert_eq!(TrayAction::from_menu_id("slint.menu.3"), None);
        assert_eq!(TrayAction::from_menu_id("dowzeNote.tray.zzz"), None);
    }

    #[test]
    fn durations() {
        let l = TrayLabels::default();
        assert_eq!(format_duration(45, &l), "45 min");
        assert_eq!(format_duration(120, &l), "2 h");
        assert_eq!(format_duration(65, &l), "1 h 5");
        assert_eq!(minutes_until(NOW, NOW + 1), 1);
        assert_eq!(minutes_until(NOW, NOW + 60), 1);
        assert_eq!(minutes_until(NOW, NOW + 61), 2);
        assert_eq!(minutes_until(NOW, NOW - 5), 1);
    }

    #[test]
    fn titles() {
        let l = TrayLabels::default();
        let mut s = TrayState::default();
        assert_eq!(tray_title(&s, &l, NOW), None);
        assert_eq!(tooltip(&s, &l, NOW), "Dowze Note");
        s.meetings = vec![meeting("a", "Réunion d'équipe produit", 21, 60)];
        assert_eq!(tray_title(&s, &l, NOW).unwrap(), "Réunion d'équ… • dans 21 min");
        assert_eq!(tooltip(&s, &l, NOW), "Dowze Note • Réunion d'équipe produit • dans 21 min");
        // en cours : 11 caractères, temps restant
        s.meetings = vec![meeting("a", "Réunion d'équipe produit", -10, 39)];
        assert_eq!(tray_title(&s, &l, NOW - 30).unwrap(), "Réunion d'é… • 40 min restantes");
        // court, sans titre, terminé ignoré
        s.meetings = vec![meeting("old", "Passée", -60, -1), meeting("b", " ", 125, 130)];
        assert_eq!(tray_title(&s, &l, NOW).unwrap(), "(Sans titre) • dans 2 h 5");
    }

    #[test]
    fn menu_layout() {
        let l = TrayLabels::default();
        let mut s = TrayState::default();
        let labels = |m: &[MenuEntry]| {
            m.iter()
                .map(|e| match e {
                    MenuEntry::Item { label, action: Some(_) } => label.clone(),
                    MenuEntry::Item { label, action: None } => format!("({label})"),
                    MenuEntry::Separator => "─".into(),
                    MenuEntry::Submenu { label, .. } => format!("{label} ▸"),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            labels(&build_menu(&s, &l, NOW)),
            [
                "Ouvrir Dowze Note",
                "Nouvelle note",
                "Démarrer l'enregistrement",
                "Réglages…",
                "Rechercher des mises à jour",
                "─",
                "Quitter",
                "Options de fermeture ▸"
            ]
        );
        s.recording = true;
        s.update = UpdateStatus::Ready { version: "1.2.0".into() };
        s.meetings = vec![meeting("2", "Cours", 90, 120), meeting("1", "Point", 21, 45)];
        let m = build_menu(&s, &l, NOW);
        assert_eq!(
            labels(&m)[..8],
            [
                "(Commence dans 21 min)",
                "Point   10:00 – 10:45",
                "─",
                "(Aujourd'hui)",
                "Cours   10:00 – 10:45",
                "─",
                "Ouvrir Dowze Note",
                "Nouvelle note"
            ]
        );
        assert!(m.contains(&item("Arrêter l'enregistrement", TrayAction::StopRecording)));
        assert!(m.contains(&item("Redémarrer pour mettre à jour", TrayAction::RestartToUpdate)));
        assert!(m.contains(&item("Point   10:00 – 10:45", TrayAction::OpenMeeting("1".into()))));
        s.update = UpdateStatus::NotInstalled("dev".into());
        assert!(!labels(&build_menu(&s, &l, NOW)).iter().any(|x| x.contains("mise")));
    }
}

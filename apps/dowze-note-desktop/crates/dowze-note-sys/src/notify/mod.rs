//! Notifications système : rappel de réunion (« Enregistrer », « Ouvrir la note »),
//! transcription terminée (« Ouvrir la note »), information.
//!
//! | OS | Moyen | Boutons | Réponse quand l'app est fermée |
//! |---|---|---|---|
//! | macOS, app empaquetée | `UNUserNotificationCenter` (catégories + délégué) | oui | oui : macOS relance l'app et livre la réponse au délégué, d'où [`Notifier::new`] **avant** la boucle d'événements |
//! | macOS, binaire nu (`cargo run`) | `osascript display notification` | non | — |
//! | Windows | toast WinRT (`tauri-winrt-notification`) | oui | non (il faudrait un activateur COM ; l'AUMID doit être celui du raccourci du menu Démarrer, posé par Velopack) |
//! | Linux | `org.freedesktop.Notifications` (`notify-rust`) | oui si le serveur annonce `actions` | non |
//!
//! Les réponses arrivent en [`SysEvent::Notification`](crate::SysEvent::Notification) ;
//! l'identifiant de la notification transporte son type et sa cible (voir
//! [`NotificationKey`]), si bien qu'une réponse reçue après relance de l'app reste
//! exploitable.

use crate::launch::{percent_decode, percent_encode};
use crate::{AppIdentity, EventSink, Result};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as imp;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as imp;

#[cfg(all(unix, not(target_os = "macos")))]
mod linux;
#[cfg(all(unix, not(target_os = "macos")))]
use linux as imp;

/// Objet d'une notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    /// Réunion qui commence : boutons « Enregistrer » et « Ouvrir la note ».
    MeetingReminder {
        /// Identifiant de l'événement.
        meeting_id: String,
    },
    /// Transcription terminée : bouton « Ouvrir la note ».
    TranscriptionDone {
        /// Note transcrite.
        note_id: String,
    },
    /// Information sans bouton.
    Info,
}

impl NotificationKind {
    /// Boutons proposés, dans l'ordre.
    pub fn buttons(&self) -> &'static [NotificationAction] {
        match self {
            NotificationKind::MeetingReminder { .. } => &[NotificationAction::Record, NotificationAction::OpenNote],
            NotificationKind::TranscriptionDone { .. } => &[NotificationAction::OpenNote],
            NotificationKind::Info => &[],
        }
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    fn category(&self) -> &'static str {
        match self {
            NotificationKind::MeetingReminder { .. } => "dowzeNote.meeting",
            NotificationKind::TranscriptionDone { .. } => "dowzeNote.transcript",
            NotificationKind::Info => "dowzeNote.info",
        }
    }
}

/// Ce que l'utilisateur a fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationAction {
    /// Bouton « Enregistrer » (créer la note de la réunion et démarrer l'enregistrement).
    Record,
    /// Bouton « Ouvrir la note ».
    OpenNote,
    /// Clic sur la notification elle-même.
    Default,
    /// Fermée sans action (macOS, Linux).
    Dismissed,
}

impl NotificationAction {
    pub(crate) fn id(self) -> &'static str {
        match self {
            NotificationAction::Record => "record",
            NotificationAction::OpenNote => "open",
            NotificationAction::Default => "default",
            NotificationAction::Dismissed => "dismissed",
        }
    }

    pub(crate) fn from_id(id: &str) -> Option<NotificationAction> {
        Some(match id {
            "record" => NotificationAction::Record,
            "open" => NotificationAction::OpenNote,
            "default" => NotificationAction::Default,
            "dismissed" | "__closed" => NotificationAction::Dismissed,
            _ => return None,
        })
    }
}

/// Réponse à une notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationResponse {
    /// Objet de la notification.
    pub kind: NotificationKind,
    /// Action.
    pub action: NotificationAction,
}

/// Notification à afficher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    /// Objet (détermine les boutons).
    pub kind: NotificationKind,
    /// Titre.
    pub title: String,
    /// Texte.
    pub body: String,
}

/// Libellés des boutons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotifierLabels {
    /// « Enregistrer ».
    pub record: String,
    /// « Ouvrir la note ».
    pub open_note: String,
}

impl Default for NotifierLabels {
    fn default() -> Self {
        NotifierLabels { record: "Enregistrer".into(), open_note: "Ouvrir la note".into() }
    }
}

impl NotifierLabels {
    pub(crate) fn label(&self, a: NotificationAction) -> &str {
        match a {
            NotificationAction::Record => &self.record,
            _ => &self.open_note,
        }
    }
}

/// Moyen d'affichage effectif.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyBackend {
    /// macOS `UNUserNotificationCenter`.
    UserNotifications,
    /// macOS hors paquet `.app` : `osascript` (sans boutons).
    AppleScript,
    /// Toasts Windows.
    WinToast,
    /// D-Bus `org.freedesktop.Notifications`.
    FreeDesktop,
}

/// Identifiant d'une notification : `dowze-note|<type>|<cible>|<numéro>` (cible encodée `%XX`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationKey {
    /// Objet.
    pub kind: NotificationKind,
    /// Numéro unique dans le processus.
    pub nonce: u64,
}

impl NotificationKey {
    /// Forme texte.
    pub fn encode(&self) -> String {
        let (k, target) = match &self.kind {
            NotificationKind::MeetingReminder { meeting_id } => ("meeting", meeting_id.as_str()),
            NotificationKind::TranscriptionDone { note_id } => ("transcript", note_id.as_str()),
            NotificationKind::Info => ("info", ""),
        };
        format!("dowze-note|{k}|{}|{}", percent_encode(target, ""), self.nonce)
    }

    /// Inverse de [`NotificationKey::encode`].
    pub fn decode(s: &str) -> Option<NotificationKey> {
        let mut parts = s.split('|');
        if parts.next()? != "dowze-note" {
            return None;
        }
        let (k, target, nonce) = (parts.next()?, percent_decode(parts.next()?)?, parts.next()?.parse().ok()?);
        if parts.next().is_some() {
            return None;
        }
        let kind = match k {
            "meeting" => NotificationKind::MeetingReminder { meeting_id: target },
            "transcript" => NotificationKind::TranscriptionDone { note_id: target },
            "info" => NotificationKind::Info,
            _ => return None,
        };
        Some(NotificationKey { kind, nonce })
    }
}

fn next_nonce() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    // Unicité aussi entre processus successifs (réponse livrée après relance).
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    t.wrapping_mul(1000).wrapping_add(N.fetch_add(1, Ordering::Relaxed) % 1000)
}

/// Service de notifications.
pub struct Notifier {
    imp: imp::Imp,
}

impl Notifier {
    /// Prépare le service (macOS : catégories et délégué ; à créer avant la boucle
    /// d'événements pour recevoir la réponse qui a relancé l'app).
    pub fn new(identity: &AppIdentity, labels: NotifierLabels, sink: EventSink) -> Result<Notifier> {
        Ok(Notifier { imp: imp::Imp::new(identity, labels, sink)? })
    }

    /// Moyen effectif.
    pub fn backend(&self) -> NotifyBackend {
        self.imp.backend()
    }

    /// macOS : demande l'autorisation (dialogue système la première fois) ; `on_result`
    /// reçoit l'accord. Ailleurs : `on_result(true)` immédiatement.
    pub fn request_authorization(&self, on_result: impl Fn(bool) + Send + Sync + 'static) {
        self.imp.request_authorization(Box::new(on_result))
    }

    /// Affiche une notification ; renvoie son identifiant ([`NotificationKey::encode`]).
    pub fn show(&self, n: &Notification) -> Result<String> {
        let key = NotificationKey { kind: n.kind.clone(), nonce: next_nonce() }.encode();
        self.imp.show(&key, n)?;
        Ok(key)
    }
}

impl std::fmt::Debug for Notifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Notifier").field("backend", &self.backend()).finish()
    }
}

/// Réponse reçue de la plateforme → événement.
pub(crate) fn response(key: &str, action: NotificationAction) -> Option<crate::SysEvent> {
    let key = NotificationKey::decode(key)?;
    Some(crate::SysEvent::Notification(NotificationResponse { kind: key.kind, action }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_roundtrip() {
        for kind in [
            NotificationKind::MeetingReminder { meeting_id: "cal|evt 42%".into() },
            NotificationKind::TranscriptionDone { note_id: "3f2504e0-4f89-41d3-9a0c-0305e82c3301".into() },
            NotificationKind::Info,
        ] {
            let key = NotificationKey { kind, nonce: next_nonce() };
            assert_eq!(NotificationKey::decode(&key.encode()), Some(key));
        }
        assert_eq!(NotificationKey::decode("autre|meeting|x|1"), None);
        assert_eq!(NotificationKey::decode("dowze-note|meeting|x|1|2"), None);
        assert_eq!(NotificationKey::decode("dowze-note|bogus|x|1"), None);
        assert_ne!(next_nonce(), next_nonce());
    }

    #[test]
    fn actions_and_buttons() {
        for a in [NotificationAction::Record, NotificationAction::OpenNote, NotificationAction::Default, NotificationAction::Dismissed] {
            assert_eq!(NotificationAction::from_id(a.id()), Some(a));
        }
        assert_eq!(
            NotificationKind::MeetingReminder { meeting_id: "m".into() }.buttons(),
            &[NotificationAction::Record, NotificationAction::OpenNote]
        );
        let key = NotificationKey { kind: NotificationKind::TranscriptionDone { note_id: "n".into() }, nonce: 7 }.encode();
        assert_eq!(
            response(&key, NotificationAction::OpenNote),
            Some(crate::SysEvent::Notification(NotificationResponse {
                kind: NotificationKind::TranscriptionDone { note_id: "n".into() },
                action: NotificationAction::OpenNote
            }))
        );
    }
}

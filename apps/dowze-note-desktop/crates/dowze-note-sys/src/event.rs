use std::sync::{mpsc, Arc};

use crate::launch::LaunchRequest;
use crate::notify::NotificationResponse;
use crate::tray::TrayAction;
use crate::update::UpdateStatus;

/// Événement remonté par un service système vers l'application.
#[derive(Clone, Debug, PartialEq)]
pub enum SysEvent {
    /// Élément du menu de l'icône choisi, ou clic sur l'icône.
    Tray(TrayAction),
    /// Réponse de l'utilisateur à une notification (bouton, clic, fermeture).
    Notification(NotificationResponse),
    /// Demande d'ouverture : second lancement (arguments transmis), fichier ou URL ouverts
    /// par l'OS (Finder, `open`, gestionnaire de protocole).
    Launch(LaunchRequest),
    /// Changement d'état des mises à jour.
    Update(UpdateStatus),
}

/// Destination des [`SysEvent`]. Appelée depuis **n'importe quel fil** (fil du tray, du
/// D-Bus, de la socket d'instance, rappel Objective-C…) : l'application la relaie vers sa
/// boucle d'événements, par exemple avec `slint::invoke_from_event_loop`.
#[derive(Clone)]
pub struct EventSink(Arc<dyn Fn(SysEvent) + Send + Sync>);

impl EventSink {
    /// Destination appelant `f` pour chaque événement.
    pub fn new(f: impl Fn(SysEvent) + Send + Sync + 'static) -> Self {
        EventSink(Arc::new(f))
    }

    /// Destination qui pousse dans un canal `std::sync::mpsc` (tests, exemples, boucle
    /// qui scrute le canal).
    pub fn channel() -> (Self, mpsc::Receiver<SysEvent>) {
        let (tx, rx) = mpsc::channel();
        let tx = std::sync::Mutex::new(tx);
        let sink = EventSink::new(move |e| {
            if let Ok(tx) = tx.lock() {
                let _ = tx.send(e);
            }
        });
        (sink, rx)
    }

    /// Destination qui ignore tout.
    pub fn noop() -> Self {
        EventSink::new(|_| {})
    }

    /// Envoie un événement.
    pub fn emit(&self, event: SysEvent) {
        log::debug!("dowze-note-sys: {event:?}");
        (self.0)(event)
    }
}

impl std::fmt::Debug for EventSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EventSink")
    }
}

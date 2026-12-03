//! Linux : `org.freedesktop.Notifications` par `notify-rust`. Les boutons exigent un
//! serveur qui annonce la capacité `actions` (GNOME Shell, KDE Plasma, dunst, mako…) ; la
//! réponse est attendue sur un fil par notification.

use super::{response, Notification, NotificationAction, NotifierLabels, NotifyBackend};
use crate::{AppIdentity, Error, EventSink, Result};

pub(super) struct Imp {
    app_name: String,
    icon: String,
    labels: NotifierLabels,
    sink: EventSink,
}

impl Imp {
    pub(super) fn new(identity: &AppIdentity, labels: NotifierLabels, sink: EventSink) -> Result<Imp> {
        Ok(Imp { app_name: identity.name.clone(), icon: identity.app_id.clone(), labels, sink })
    }

    pub(super) fn backend(&self) -> NotifyBackend {
        NotifyBackend::FreeDesktop
    }

    pub(super) fn request_authorization(&self, on_result: Box<dyn Fn(bool) + Send + Sync>) {
        on_result(true)
    }

    pub(super) fn show(&self, key: &str, n: &Notification) -> Result<()> {
        let mut notif = notify_rust::Notification::new();
        notif.appname(&self.app_name).summary(&n.title).body(&n.body).icon(&self.icon);
        if !n.kind.buttons().is_empty() {
            notif.action("default", &self.labels.open_note);
            for a in n.kind.buttons() {
                notif.action(a.id(), self.labels.label(*a));
            }
        }
        let handle = notif.show().map_err(Error::platform)?;
        if n.kind.buttons().is_empty() {
            return Ok(());
        }
        let (sink, key) = (self.sink.clone(), key.to_string());
        std::thread::Builder::new()
            .name("dowze-note-notification".into())
            .spawn(move || {
                handle.wait_for_action(|action| {
                    let action = NotificationAction::from_id(action).unwrap_or(NotificationAction::Default);
                    if let Some(e) = response(&key, action) {
                        sink.emit(e);
                    }
                })
            })
            .map(drop)
            .map_err(Error::from)
    }
}

//! macOS : `UNUserNotificationCenter` dans une app empaquetée, `osascript` sinon.
//!
//! `UNUserNotificationCenter.currentNotificationCenter` lève une exception Objective-C
//! (« bundleProxyForCurrentProcess is nil ») dans un binaire hors `.app` : on ne l'appelle
//! jamais dans ce cas ([`crate::macos::is_bundled`]).

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, AllocAnyThread, DefinedClass};
use objc2_foundation::{NSArray, NSError, NSSet, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification, UNNotificationAction,
    UNNotificationActionOptions, UNNotificationCategory, UNNotificationCategoryOptions,
    UNNotificationDefaultActionIdentifier, UNNotificationDismissActionIdentifier, UNNotificationPresentationOptions,
    UNNotificationRequest, UNNotificationResponse, UNNotificationSound, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};

use super::{response, Notification, NotificationAction, NotificationKind, NotifierLabels, NotifyBackend};
use crate::{AppIdentity, Error, EventSink, Result};

pub(super) struct DelegateIvars {
    sink: EventSink,
}

define_class!(
    // Nom généré par objc2 (module + version) : pas de collision possible.
    #[unsafe(super(NSObject))]
    #[ivars = DelegateIvars]
    pub(super) struct NotificationDelegate;

    unsafe impl NSObjectProtocol for NotificationDelegate {}

    unsafe impl UNUserNotificationCenterDelegate for NotificationDelegate {
        /// App au premier plan : afficher quand même la bannière.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            completion: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            completion.call((UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            resp: &UNNotificationResponse,
            completion: &block2::DynBlock<dyn Fn()>,
        ) {
            let action_id = resp.actionIdentifier();
            // SAFETY: constantes du framework, toujours définies.
            let (default_id, dismiss_id) =
                unsafe { (UNNotificationDefaultActionIdentifier, UNNotificationDismissActionIdentifier) };
            let action = if &*action_id == default_id {
                Some(NotificationAction::Default)
            } else if &*action_id == dismiss_id {
                Some(NotificationAction::Dismissed)
            } else {
                NotificationAction::from_id(&action_id.to_string())
            };
            let key = resp.notification().request().identifier().to_string();
            if let Some(event) = action.and_then(|a| response(&key, a)) {
                self.ivars().sink.emit(event);
            }
            completion.call(());
        }
    }
);

impl NotificationDelegate {
    fn new(sink: EventSink) -> Retained<Self> {
        let this = Self::alloc().set_ivars(DelegateIvars { sink });
        // SAFETY: init de NSObject.
        unsafe { msg_send![super(this), init] }
    }
}

pub(super) enum Imp {
    Center { center: Retained<UNUserNotificationCenter>, _delegate: Retained<NotificationDelegate> },
    Script { app_name: String },
}

fn category(id: &str, kind: &NotificationKind, labels: &NotifierLabels) -> Retained<UNNotificationCategory> {
    let actions: Vec<Retained<UNNotificationAction>> = kind
        .buttons()
        .iter()
        .map(|a| {
            UNNotificationAction::actionWithIdentifier_title_options(
                &NSString::from_str(a.id()),
                &NSString::from_str(labels.label(*a)),
                UNNotificationActionOptions::Foreground,
            )
        })
        .collect();
    UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
        &NSString::from_str(id),
        &NSArray::from_retained_slice(&actions),
        &NSArray::new(),
        UNNotificationCategoryOptions::CustomDismissAction,
    )
}

impl Imp {
    pub(super) fn new(identity: &AppIdentity, labels: NotifierLabels, sink: EventSink) -> Result<Imp> {
        if !crate::macos::is_bundled() {
            log::info!("dowze-note-sys: binaire hors .app : notifications par osascript, sans boutons");
            return Ok(Imp::Script { app_name: identity.name.clone() });
        }
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let delegate = NotificationDelegate::new(sink);
        center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        let kinds = [
            NotificationKind::MeetingReminder { meeting_id: String::new() },
            NotificationKind::TranscriptionDone { note_id: String::new() },
        ];
        let cats: Vec<_> = kinds.iter().map(|k| category(k.category(), k, &labels)).collect();
        center.setNotificationCategories(&NSSet::from_retained_slice(&cats));
        Ok(Imp::Center { center, _delegate: delegate })
    }

    pub(super) fn backend(&self) -> NotifyBackend {
        match self {
            Imp::Center { .. } => NotifyBackend::UserNotifications,
            Imp::Script { .. } => NotifyBackend::AppleScript,
        }
    }

    pub(super) fn request_authorization(&self, on_result: Box<dyn Fn(bool) + Send + Sync>) {
        match self {
            Imp::Center { center, .. } => {
                let block = RcBlock::new(move |granted: Bool, err: *mut NSError| {
                    if !err.is_null() {
                        // SAFETY: NSError non nul fourni par le framework pour la durée de l'appel.
                        log::warn!("dowze-note-sys: autorisation des notifications : {:?}", unsafe { &*err });
                    }
                    on_result(granted.as_bool());
                });
                center.requestAuthorizationWithOptions_completionHandler(
                    UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
                    &block,
                );
            }
            Imp::Script { .. } => on_result(true),
        }
    }

    pub(super) fn show(&self, key: &str, n: &Notification) -> Result<()> {
        match self {
            Imp::Center { center, .. } => {
                let content = UNMutableNotificationContent::new();
                content.setTitle(&NSString::from_str(&n.title));
                content.setBody(&NSString::from_str(&n.body));
                content.setCategoryIdentifier(&NSString::from_str(n.kind.category()));
                content.setSound(Some(&UNNotificationSound::defaultSound()));
                let request =
                    UNNotificationRequest::requestWithIdentifier_content_trigger(&NSString::from_str(key), &content, None);
                let done = RcBlock::new(|err: *mut NSError| {
                    if !err.is_null() {
                        // SAFETY: voir plus haut.
                        log::warn!("dowze-note-sys: notification refusée : {:?}", unsafe { &*err });
                    }
                });
                center.addNotificationRequest_withCompletionHandler(&request, Some(&done));
                Ok(())
            }
            Imp::Script { app_name } => {
                let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
                let script = format!(
                    "display notification \"{}\" with title \"{}\" subtitle \"{}\"",
                    esc(&n.body),
                    esc(app_name),
                    esc(&n.title)
                );
                let status = std::process::Command::new("/usr/bin/osascript").arg("-e").arg(script).status()?;
                if status.success() {
                    Ok(())
                } else {
                    Err(Error::Platform(format!("osascript : {status}")))
                }
            }
        }
    }
}

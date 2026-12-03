//! Délégué de scène (`UIWindowSceneDelegate`) : une fenêtre par scène (multi-fenêtre sur iPad,
//! Stage Manager). Chaque scène a sa bibliothèque et peut ouvrir une note précise (activité
//! [`super::ACTIVITY_OPEN_NOTE`] : « Ouvrir dans une nouvelle fenêtre », glisser une note hors
//! de la fenêtre, restauration d'état).

use dowze_note_ios_core::l10n::tk;
use std::cell::RefCell;

use objc2::Message;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{define_class, msg_send, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{NSSet, NSString, NSUserActivity};
use objc2_ui_kit::{UIOpenURLContext, UIResponder, UIScene, UISceneConnectionOptions, UISceneDelegate, UISceneSession, UIWindow, UIWindowScene, UIWindowSceneDelegate};

use super::{state, ACTIVITY_NOTE_KEY, ACTIVITY_OPEN_NOTE};
use crate::ui::library::Root;

#[derive(Default)]
pub struct SceneIvars {
    window: RefCell<Option<Retained<UIWindow>>>,
    root: RefCell<Option<Root>>,
}

define_class!(
    /// Délégué de scène. UIKit l'instancie avec `init` (classe donnée par
    /// `UISceneConfiguration.delegateClass`) : les ivars sont posées dans `init`.
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteSceneDelegate"]
    #[ivars = SceneIvars]
    pub struct SceneDelegate;

    impl SceneDelegate {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Option<Retained<Self>> {
            let this = this.set_ivars(SceneIvars::default());
            unsafe { msg_send![super(this), init] }
        }
    }

    unsafe impl NSObjectProtocol for SceneDelegate {}

    unsafe impl UISceneDelegate for SceneDelegate {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn will_connect(&self, scene: &UIScene, _session: &UISceneSession, options: &UISceneConnectionOptions) {
            let Some(ws) = scene.downcast_ref::<UIWindowScene>() else { return };
            self.connect(ws);
            for ctx in options.URLContexts().iter() {
                self.open_url_context(&ctx);
            }
            for act in options.userActivities().iter() {
                self.continue_activity(&act);
            }
        }

        #[unsafe(method(sceneDidDisconnect:))]
        fn did_disconnect(&self, _scene: &UIScene) {
            if let Some(root) = self.ivars().root.borrow_mut().take() {
                root.close();
            }
            state::persist_all();
        }

        #[unsafe(method(sceneDidEnterBackground:))]
        fn did_enter_background(&self, _scene: &UIScene) {
            state::persist_all();
            crate::audio::app_did_enter_background();
        }

        #[unsafe(method(scene:openURLContexts:))]
        fn open_urls(&self, _scene: &UIScene, contexts: &NSSet<UIOpenURLContext>) {
            for ctx in contexts.iter() {
                self.open_url_context(&ctx);
            }
        }

        #[unsafe(method(scene:continueUserActivity:))]
        fn continue_user_activity(&self, _scene: &UIScene, activity: &NSUserActivity) {
            self.continue_activity(activity);
        }

        #[unsafe(method_id(stateRestorationActivityForScene:))]
        fn restoration_activity(&self, _scene: &UIScene) -> Option<Retained<NSUserActivity>> {
            self.ivars().root.borrow().as_ref().and_then(|r| r.open_note_id()).map(|n| open_note_activity(&n))
        }
    }

    unsafe impl UIWindowSceneDelegate for SceneDelegate {
        #[unsafe(method_id(window))]
        fn window(&self) -> Option<Retained<UIWindow>> {
            self.ivars().window.borrow().clone()
        }

        #[unsafe(method(setWindow:))]
        fn set_window(&self, window: Option<&UIWindow>) {
            *self.ivars().window.borrow_mut() = window.map(|w| w.retain());
        }
    }
);

impl SceneDelegate {
    fn connect(&self, ws: &UIWindowScene) {
        let mtm = MainThreadMarker::from(self);
        let window = UIWindow::initWithWindowScene(UIWindow::alloc(mtm), ws);
        let root = Root::new(mtm);
        window.setRootViewController(Some(root.controller()));
        root.apply_appearance(&window);
        window.makeKeyAndVisible();
        // Titre de la fenêtre (sélecteur de fenêtres, Stage Manager).
        ws.setTitle(Some(&NSString::from_str("Dowze Note")));
        *self.ivars().window.borrow_mut() = Some(window);
        *self.ivars().root.borrow_mut() = Some(root);
        // Rappels du calendrier, outils du chat, liens `dowze-note://note/…` : fenêtre active.
        let weak = objc2::rc::Weak::from_retained(&self.retain());
        crate::services::set_note_opener(move |id, record| {
            let Some(d) = weak.load() else { return };
            let root = d.ivars().root.borrow();
            if let Some(root) = root.as_ref() {
                if record {
                    root.open_note_recording(id);
                } else {
                    root.open_note(id);
                }
            }
        });
    }

    fn open_url_context(&self, ctx: &UIOpenURLContext) {
        let url = ctx.URL();
        // Liens `dowze-note://` (retour OAuth du calendrier, Stripe, note).
        if url.scheme().is_some_and(|s| s.to_string().eq_ignore_ascii_case(dowze_note_ios_core::links::SCHEME)) {
            if let Some(s) = url.absoluteString() {
                crate::services::route_link(&s.to_string());
            }
            return;
        }
        let open_in_place = ctx.options().openInPlace();
        match crate::files::import_url(&url, open_in_place) {
            Ok(id) => {
                if let Some(root) = self.ivars().root.borrow().as_ref() {
                    root.open_note(&id);
                }
            }
            Err(e) => {
                if let Some(root) = self.ivars().root.borrow().as_ref() {
                    root.show_error(tk("ios-app-import-impossible"), &e);
                }
            }
        }
    }

    fn continue_activity(&self, act: &NSUserActivity) {
        if act.activityType().to_string() != ACTIVITY_OPEN_NOTE {
            return;
        }
        let Some(info) = act.userInfo() else { return };
        let key = NSString::from_str(ACTIVITY_NOTE_KEY);
        let Some(v) = info.objectForKey(&key) else { return };
        let Some(id) = v.downcast_ref::<NSString>().map(|s| s.to_string()).filter(|s| !s.is_empty()) else { return };
        if let Some(root) = self.ivars().root.borrow().as_ref() {
            root.open_note(&id);
        }
    }
}

/// Activité « ouvrir cette note » (nouvelle fenêtre, glisser hors de la fenêtre, restauration).
pub fn open_note_activity(note: &str) -> Retained<NSUserActivity> {
    let act = NSUserActivity::initWithActivityType(NSUserActivity::alloc(), &NSString::from_str(ACTIVITY_OPEN_NOTE));
    let key = NSString::from_str(ACTIVITY_NOTE_KEY);
    let val = NSString::from_str(note);
    let info = objc2_foundation::NSDictionary::<NSString, AnyObject>::from_slices(&[&*key], &[&*val as &AnyObject]);
    // SAFETY : clés et valeurs de liste de propriétés ; `NSDictionary` générique vu comme
    // `NSDictionary<AnyObject, AnyObject>`.
    unsafe { act.setUserInfo(Some(info.cast_unchecked())) };
    act.setTitle(Some(&NSString::from_str(tk("ios-app-ouvrir-note"))));
    act
}

/// Demande une nouvelle fenêtre (scène) qui ouvre `note` (vide : bibliothèque seule).
pub fn open_in_new_window(note: &str, mtm: MainThreadMarker) {
    // Une fenêtre par note : si la note est déjà ouverte ailleurs, cette fenêtre passe devant.
    if let Some(sess) = state::with(|a| a.windows.session_for(note).map(str::to_owned)).flatten().filter(|_| !note.is_empty()) {
        activate_session(&sess, mtm);
        return;
    }
    let app = objc2_ui_kit::UIApplication::sharedApplication(mtm);
    // iPadOS 17+ : `activateSceneSessionForRequest:errorHandler:` (sur iPhone, la scène
    // existante est réutilisée par le système).
    let req = objc2_ui_kit::UISceneSessionActivationRequest::requestWithRole(unsafe { objc2_ui_kit::UIWindowSceneSessionRoleApplication });
    // Sans note : simple nouvelle fenêtre de bibliothèque.
    if !note.is_empty() {
        req.setUserActivity(Some(&open_note_activity(note)));
    }
    app.activateSceneSessionForRequest_errorHandler(&req, None);
}

/// Met au premier plan la fenêtre de la session `id` (une fenêtre par note).
pub fn activate_session(id: &str, mtm: MainThreadMarker) {
    let app = objc2_ui_kit::UIApplication::sharedApplication(mtm);
    let session = app.openSessions().iter().find(|s| s.persistentIdentifier().to_string() == id);
    match session {
        Some(s) => {
            let req = objc2_ui_kit::UISceneSessionActivationRequest::requestWithSession(&s);
            app.activateSceneSessionForRequest_errorHandler(&req, None);
        }
        None => log::warn!("dowze-note: fenêtre {id} introuvable"),
    }
}

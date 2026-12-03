//! Délégué d'application (`UIApplicationDelegate`) défini en Rust.

use dowze_note_ios_core::l10n::tk;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, ClassType, MainThreadOnly};
use objc2_foundation::{NSDictionary, NSSet, NSString};
use objc2_ui_kit::{UIApplication, UIApplicationDelegate, UIApplicationLaunchOptionsKey, UIMenuBuilder, UIResponder, UISceneConfiguration, UISceneConnectionOptions, UISceneSession};

use super::{defaults, scene::SceneDelegate, state};

define_class!(
    /// Délégué d'application. Instancié par UIKit (`UIApplicationMain`) : pas d'ivars.
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteAppDelegate"]
    pub struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl UIApplicationDelegate for AppDelegate {
        #[unsafe(method(application:didFinishLaunchingWithOptions:))]
        fn did_finish_launching(&self, _app: &UIApplication, _options: Option<&NSDictionary<UIApplicationLaunchOptionsKey, AnyObject>>) -> bool {
            launch();
            true
        }

        #[unsafe(method_id(application:configurationForConnectingSceneSession:options:))]
        fn configuration_for_connecting(&self, _app: &UIApplication, session: &UISceneSession, _options: &UISceneConnectionOptions) -> Retained<UISceneConfiguration> {
            let role = session.role();
            // Écran externe (AirPlay, USB-C) : scène non interactive de présentation.
            let external = role.isEqualToString(unsafe { objc2_ui_kit::UIWindowSceneSessionRoleExternalDisplayNonInteractive });
            let name = if external { tk("ios-app-presentation") } else { tk("ios-app-defaut") };
            let cfg = UISceneConfiguration::configurationWithName_sessionRole(Some(&NSString::from_str(name)), &role, self.mtm());
            // SAFETY : classes de délégués de scène valides (UIWindowSceneDelegate).
            unsafe {
                if external {
                    cfg.setDelegateClass(Some(crate::ui::presentation::ExternalSceneDelegate::class()));
                } else {
                    cfg.setDelegateClass(Some(SceneDelegate::class()));
                }
            }
            cfg
        }

        #[unsafe(method(application:didDiscardSceneSessions:))]
        fn did_discard_sessions(&self, _app: &UIApplication, _sessions: &NSSet<UISceneSession>) {}

        #[unsafe(method(applicationWillTerminate:))]
        fn will_terminate(&self, _app: &UIApplication) {
            state::persist_all();
        }

        #[unsafe(method(applicationDidReceiveMemoryWarning:))]
        fn memory_warning(&self, _app: &UIApplication) {
            crate::canvas::view::trim_all_caches();
        }
    }

    impl AppDelegate {
        /// Barre des menus d'iPadOS (et panneau « maintenir ⌘ ») : commandes de Dowze Note.
        #[unsafe(method(buildMenuWithBuilder:))]
        fn build_menu(&self, builder: &ProtocolObject<dyn UIMenuBuilder>) {
            crate::ui::keys::build_main_menu(builder, self.mtm());
        }
    }
);

/// Démarrage : journal, bibliothèque SQLite dans « Application Support », session audio.
fn launch() {
    // Langue de l'interface : la première des langues préférées de l'appareil prise en charge
    // (cœur et coquille), avant toute vue.
    let langs: Vec<String> = objc2_foundation::NSLocale::preferredLanguages().iter().map(|s| s.to_string()).collect();
    let locale = dowze_note_ios_core::l10n::set_locale(&dowze_note_ios_core::l10n::preferred_locale(&langs));
    log::info!("dowze-note: langue {locale}");
    crate::files::ensure_dirs();
    let prefs = defaults::load_prefs();
    let db = crate::files::database_path();
    if let Err(e) = state::init(db.to_str(), prefs.clone()) {
        log::error!("dowze-note: bibliothèque illisible ({e}) ; repli en mémoire");
        let _ = state::init(None, prefs);
    }
    crate::audio::configure_session_category();
    crate::services::init(objc2::MainThreadMarker::new().expect("thread principal"));
    state::start_clock();
}

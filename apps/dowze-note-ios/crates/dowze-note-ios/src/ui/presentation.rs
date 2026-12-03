//! Présentation sur écran externe (spec 47) : quand un écran (AirPlay, USB-C/HDMI) est branché,
//! iPadOS connecte une scène de rôle `UIWindowSceneSessionRoleExternalDisplayNonInteractive` ;
//! son délégué Rust y pose une fenêtre dont le canevas **recopie** la note présentée — même zone
//! que la vue du présentateur, à la définition de l'écran (laser et trait en cours compris),
//! comme la fenêtre de présentation du bureau. Sans présentation, l'écran montre une page neutre.

use std::cell::{Cell, RefCell};

use dowze_note_ios_core::theme::Token;
use objc2::rc::{Allocated, Retained, Weak};
use objc2::runtime::{NSObject, NSObjectProtocol};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIResponder, UIScene, UISceneConnectionOptions, UISceneDelegate, UISceneSession, UIViewController, UIWindow, UIWindowScene, UIWindowSceneDelegate};

use super::theme;
use super::util;
use crate::app::state::{self, Change};
use crate::canvas::view::CanvasView;

#[derive(Default)]
pub struct ExternalIvars {
    window: RefCell<Option<Retained<UIWindow>>>,
    controller: RefCell<Option<Retained<PresentationController>>>,
    observer: Cell<u64>,
}

define_class!(
    /// Délégué de la scène de l'écran externe (non interactive).
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteExternalSceneDelegate"]
    #[ivars = ExternalIvars]
    pub struct ExternalSceneDelegate;

    impl ExternalSceneDelegate {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Option<Retained<Self>> {
            let this = this.set_ivars(ExternalIvars::default());
            unsafe { msg_send![super(this), init] }
        }
    }

    unsafe impl NSObjectProtocol for ExternalSceneDelegate {}

    unsafe impl UISceneDelegate for ExternalSceneDelegate {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn will_connect(&self, scene: &UIScene, _session: &UISceneSession, _options: &UISceneConnectionOptions) {
            let Some(ws) = scene.downcast_ref::<UIWindowScene>() else { return };
            let mtm = self.mtm();
            let window = UIWindow::initWithWindowScene(UIWindow::alloc(mtm), ws);
            let vc = PresentationController::new(mtm);
            window.setRootViewController(Some(&vc));
            window.setHidden(false);
            let weak = Weak::from_retained(&vc);
            let token = state::observe(move |c| {
                if matches!(c, Change::Ui) {
                    if let Some(v) = weak.load() {
                        v.refresh();
                    }
                }
            });
            self.ivars().observer.set(token);
            *self.ivars().window.borrow_mut() = Some(window);
            *self.ivars().controller.borrow_mut() = Some(vc);
        }

        #[unsafe(method(sceneDidDisconnect:))]
        fn did_disconnect(&self, _scene: &UIScene) {
            state::unobserve(self.ivars().observer.get());
            self.ivars().controller.borrow_mut().take();
            self.ivars().window.borrow_mut().take();
            // Écran débranché : la présentation s'arrête.
            state::set_presenting(None);
        }
    }

    unsafe impl UIWindowSceneDelegate for ExternalSceneDelegate {}
);

pub struct PresentationIvars {
    canvas: RefCell<Option<(u64, Retained<CanvasView>)>>,
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNotePresentationController"]
    #[ivars = PresentationIvars]
    pub struct PresentationController;

    impl PresentationController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            self.refresh();
        }
    }
);

impl PresentationController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(PresentationIvars { canvas: RefCell::new(None) });
        unsafe { msg_send![super(this), init] }
    }

    /// Note présentée changée (ou présentation arrêtée).
    pub fn refresh(&self) {
        let Some(view) = self.view() else { return };
        let presenting = state::with(|a| a.presenting).flatten();
        let current = self.ivars().canvas.borrow().as_ref().map(|(h, _)| *h);
        if presenting == current {
            return;
        }
        if let Some((_, c)) = self.ivars().canvas.borrow_mut().take() {
            c.removeFromSuperview();
        }
        for v in view.subviews().iter() {
            v.removeFromSuperview();
        }
        view.setBackgroundColor(Some(&theme::color(Token::Desk)));
        match presenting {
            Some(h) => {
                let c = CanvasView::new_display(self.mtm(), h);
                view.addSubview(&c);
                util::pin_edges(&c, &view, 0.0);
                *self.ivars().canvas.borrow_mut() = Some((h, c));
            }
            None => {
                let l = util::label("Dowze Note", unsafe { objc2_ui_kit::UIFontTextStyleLargeTitle }, self.mtm());
                unsafe { l.setTextColor(Some(&theme::color(Token::TextDim))) };
                view.addSubview(&l);
                util::activate(&[l.centerXAnchor().constraintEqualToAnchor(&view.centerXAnchor()), l.centerYAnchor().constraintEqualToAnchor(&view.centerYAnchor())]);
            }
        }
    }
}

/// Le contrôleur du présentateur peut-il présenter ? (un écran externe est connecté).
pub fn external_display_connected(mtm: MainThreadMarker) -> bool {
    let app = objc2_ui_kit::UIApplication::sharedApplication(mtm);
    let role = unsafe { objc2_ui_kit::UIWindowSceneSessionRoleExternalDisplayNonInteractive };
    app.connectedScenes().iter().any(|s| s.session().role().isEqualToString(role))
}

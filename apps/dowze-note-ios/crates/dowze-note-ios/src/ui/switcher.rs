//! Sélecteur de notes (spec 39) : champ de recherche et liste des notes (dernières ouvertes,
//! puis modifiées, filtrées par titre ou extrait : `nb_app::tabs::switcher_entries`).
//! Sur iPhone, c'est le moyen de passer d'une note à l'autre (une seule fenêtre) ; sur iPad
//! (⌘⇧S), la note choisie s'ouvre dans sa propre fenêtre si elle en a déjà une.

use dowze_note_ios_core::l10n::tk;
use std::cell::{OnceCell, RefCell};

use dowze_note_ios_core::theme::Token;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIButton, UIButtonConfiguration, UIControlEvents, UILayoutConstraintAxis, UIResponder, UIScrollView, UISearchTextField, UIStackView, UIViewController};

use super::theme;
use super::util::{self, action, ns, ActionTarget};
use crate::app::state;

type Pick = Box<dyn Fn(String)>;

pub struct SwitcherIvars {
    on_pick: Pick,
    stack: OnceCell<Retained<UIStackView>>,
    field: OnceCell<Retained<UISearchTextField>>,
    targets: RefCell<Vec<Retained<ActionTarget>>>,
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteNoteSwitcher"]
    #[ivars = SwitcherIvars]
    pub struct SwitcherController;

    impl SwitcherController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            self.setup();
        }

        #[unsafe(method(viewDidAppear:))]
        fn view_did_appear(&self, animated: bool) {
            let _: () = unsafe { msg_send![super(self), viewDidAppear: animated] };
            if let Some(f) = self.ivars().field.get() {
                f.becomeFirstResponder();
            }
        }
    }
);

impl SwitcherController {
    pub fn new(mtm: MainThreadMarker, on_pick: impl Fn(String) + 'static) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SwitcherIvars { on_pick: Box::new(on_pick), stack: OnceCell::new(), field: OnceCell::new(), targets: RefCell::new(Vec::new()) });
        let vc: Retained<Self> = unsafe { msg_send![super(this), init] };
        vc.setTitle(Some(&ns(tk("ios-switcher-changer-note"))));
        vc
    }

    fn setup(&self) {
        let mtm = self.mtm();
        let view = self.view().expect("vue");
        view.setBackgroundColor(Some(&theme::color(Token::Background)));
        let field = UISearchTextField::new(mtm);
        field.setPlaceholder(Some(&ns(tk("ios-switcher-rechercher-note"))));
        util::ax_label(&field, tk("ios-switcher-rechercher-note"));
        let weak = objc2::rc::Weak::from_retained(&objc2::Message::retain(self));
        let t = ActionTarget::new(mtm, move |_s: &AnyObject| {
            if let Some(v) = weak.load() {
                v.reload();
            }
        });
        unsafe { field.addTarget_action_forControlEvents(Some(&t), ActionTarget::sel(), UIControlEvents::EditingChanged) };
        self.ivars().targets.borrow_mut().push(t);
        let scroll = UIScrollView::new(mtm);
        let stack = UIStackView::new(mtm);
        stack.setAxis(UILayoutConstraintAxis::Vertical);
        stack.setSpacing(2.0);
        stack.setTranslatesAutoresizingMaskIntoConstraints(false);
        scroll.addSubview(&stack);
        field.setTranslatesAutoresizingMaskIntoConstraints(false);
        scroll.setTranslatesAutoresizingMaskIntoConstraints(false);
        view.addSubview(&field);
        view.addSubview(&scroll);
        let g = view.safeAreaLayoutGuide();
        util::activate(&[
            field.topAnchor().constraintEqualToAnchor_constant(&g.topAnchor(), 12.0),
            field.leadingAnchor().constraintEqualToAnchor_constant(&g.leadingAnchor(), 16.0),
            field.trailingAnchor().constraintEqualToAnchor_constant(&g.trailingAnchor(), -16.0),
            scroll.topAnchor().constraintEqualToAnchor_constant(&field.bottomAnchor(), 8.0),
            scroll.leadingAnchor().constraintEqualToAnchor(&g.leadingAnchor()),
            scroll.trailingAnchor().constraintEqualToAnchor(&g.trailingAnchor()),
            scroll.bottomAnchor().constraintEqualToAnchor(&g.bottomAnchor()),
            stack.topAnchor().constraintEqualToAnchor(&scroll.contentLayoutGuide().topAnchor()),
            stack.bottomAnchor().constraintEqualToAnchor(&scroll.contentLayoutGuide().bottomAnchor()),
            stack.leadingAnchor().constraintEqualToAnchor_constant(&scroll.frameLayoutGuide().leadingAnchor(), 16.0),
            stack.trailingAnchor().constraintEqualToAnchor_constant(&scroll.frameLayoutGuide().trailingAnchor(), -16.0),
        ]);
        let _ = self.ivars().stack.set(stack);
        let _ = self.ivars().field.set(field);
        self.reload();
    }

    fn reload(&self) {
        let mtm = self.mtm();
        let Some(stack) = self.ivars().stack.get() else { return };
        for v in stack.arrangedSubviews().iter() {
            v.removeFromSuperview();
        }
        let q = self.ivars().field.get().and_then(|f| f.text()).map(|t| t.to_string()).unwrap_or_default();
        let entries = state::with(|a| nb_app::tabs::switcher_entries(&a.core.lib, &q)).unwrap_or_default();
        if entries.is_empty() {
            stack.addArrangedSubview(&util::label(tk("ios-switcher-aucune-note"), unsafe { objc2_ui_kit::UIFontTextStyleBody }, mtm));
        }
        let weak = objc2::rc::Weak::from_retained(&objc2::Message::retain(self));
        for e in entries {
            let cfg = UIButtonConfiguration::plainButtonConfiguration(mtm);
            cfg.setTitle(Some(&ns(if e.title.trim().is_empty() { tk("ios-common-note-sans-titre") } else { &e.title })));
            cfg.setSubtitle(Some(&ns(&e.subtitle)));
            cfg.setImage(util::symbol("doc.text").as_deref());
            cfg.setImagePadding(10.0);
            let (id, w) = (e.id.clone(), weak.clone());
            let act = action(&e.title, None, mtm, move || {
                let Some(v) = w.load() else { return };
                let id = id.clone();
                v.dismissViewControllerAnimated_completion(true, None);
                (v.ivars().on_pick)(id);
            });
            let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, Some(&act));
            b.setContentHorizontalAlignment(objc2_ui_kit::UIControlContentHorizontalAlignment::Leading);
            util::ax_label(&b, &format!("{}, {}", e.title, e.subtitle));
            stack.addArrangedSubview(&b);
        }
    }
}

//! Panneau reconstruisible : pile verticale défilante remplie par une fermeture, rappelée à
//! chaque `reload` (paquets d'étude, révision, modèles, autocollants, recherche dans la note).

use std::cell::{OnceCell, RefCell};

use dowze_note_ios_core::theme::Token;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly, Message};
use objc2_ui_kit::{UIButton, UIButtonConfiguration, UIControl, UIControlEvents, UILayoutConstraintAxis, UIResponder, UIScrollView, UIStackView, UIViewController};

use super::theme;
use super::util::{self, action, ns, ActionTarget};

type Build = Box<dyn Fn(&ListPanel, &UIStackView)>;

pub struct ListIvars {
    build: Build,
    stack: OnceCell<Retained<UIStackView>>,
    targets: RefCell<Vec<Retained<ActionTarget>>>,
    observer: std::cell::Cell<Option<u64>>,
}

impl Drop for ListIvars {
    fn drop(&mut self) {
        if let Some(t) = self.observer.get() {
            crate::app::state::unobserve(t);
        }
    }
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteListPanel"]
    #[ivars = ListIvars]
    pub struct ListPanel;

    impl ListPanel {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            let mtm = self.mtm();
            let view = self.view().expect("vue");
            view.setBackgroundColor(Some(&theme::color(Token::Background)));
            let scroll = UIScrollView::new(mtm);
            view.addSubview(&scroll);
            util::pin_edges(&scroll, &view, 0.0);
            let stack = UIStackView::new(mtm);
            stack.setAxis(UILayoutConstraintAxis::Vertical);
            stack.setSpacing(10.0);
            stack.setTranslatesAutoresizingMaskIntoConstraints(false);
            scroll.addSubview(&stack);
            util::activate(&[
                stack.topAnchor().constraintEqualToAnchor_constant(&scroll.contentLayoutGuide().topAnchor(), 16.0),
                stack.bottomAnchor().constraintEqualToAnchor_constant(&scroll.contentLayoutGuide().bottomAnchor(), -24.0),
                stack.leadingAnchor().constraintEqualToAnchor_constant(&scroll.frameLayoutGuide().leadingAnchor(), 16.0),
                stack.trailingAnchor().constraintEqualToAnchor_constant(&scroll.frameLayoutGuide().trailingAnchor(), -16.0),
            ]);
            let _ = self.ivars().stack.set(stack);
            self.reload();
        }
    }
);

impl ListPanel {
    pub fn new(mtm: MainThreadMarker, title: &str, build: impl Fn(&ListPanel, &UIStackView) + 'static) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ListIvars { build: Box::new(build), stack: OnceCell::new(), targets: RefCell::new(Vec::new()), observer: std::cell::Cell::new(None) });
        let vc: Retained<Self> = unsafe { msg_send![super(this), init] };
        vc.setTitle(Some(&ns(title)));
        vc
    }

    /// Vide puis reconstruit la pile.
    pub fn reload(&self) {
        let Some(stack) = self.ivars().stack.get() else { return };
        for v in stack.arrangedSubviews().iter() {
            v.removeFromSuperview();
        }
        self.ivars().targets.borrow_mut().clear();
        (self.ivars().build)(self, stack);
    }

    /// Recharge le panneau à chaque changement d'état retenu par `filter` (tant qu'il vit).
    pub fn reload_on(&self, filter: impl Fn(&crate::app::state::Change) -> bool + 'static) {
        let weak = self.weak();
        let t = crate::app::state::observe(move |c| {
            if filter(c) {
                if let Some(p) = weak.load() {
                    p.reload();
                }
            }
        });
        if let Some(old) = self.ivars().observer.replace(Some(t)) {
            crate::app::state::unobserve(old);
        }
    }

    /// Référence faible (fermetures des boutons).
    pub fn weak(&self) -> Weak<ListPanel> {
        Weak::from_retained(&self.retain())
    }

    /// Cible d'action gardée jusqu'au prochain `reload`.
    pub fn on(&self, control: &UIControl, events: UIControlEvents, f: impl Fn(&AnyObject) + 'static) {
        let t = ActionTarget::new(self.mtm(), f);
        unsafe { control.addTarget_action_forControlEvents(Some(&t), ActionTarget::sel(), events) };
        self.ivars().targets.borrow_mut().push(t);
    }

    /// Ligne-bouton (titre, sous-titre, symbole) avec action et menu facultatif.
    pub fn row(&self, stack: &UIStackView, title: &str, subtitle: &str, symbol: &str, f: Option<Box<dyn Fn()>>, menu: Option<Retained<objc2_ui_kit::UIMenu>>) -> Retained<UIButton> {
        let mtm = self.mtm();
        let cfg = UIButtonConfiguration::grayButtonConfiguration(mtm);
        cfg.setTitle(Some(&ns(title)));
        if !subtitle.is_empty() {
            cfg.setSubtitle(Some(&ns(subtitle)));
        }
        cfg.setImage(util::symbol(symbol).as_deref());
        cfg.setImagePadding(10.0);
        let act = f.map(|f| action(title, None, mtm, f));
        let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, act.as_deref());
        b.setContentHorizontalAlignment(objc2_ui_kit::UIControlContentHorizontalAlignment::Leading);
        if let Some(m) = menu {
            let primary = act.is_none();
            b.setMenu(Some(&m));
            b.setShowsMenuAsPrimaryAction(primary);
        }
        util::ax_label(&b, &if subtitle.is_empty() { title.to_owned() } else { format!("{title}, {subtitle}") });
        stack.addArrangedSubview(&b);
        b
    }

    /// Titre de section.
    pub fn header(&self, stack: &UIStackView, text: &str) {
        let l = util::label(text, unsafe { objc2_ui_kit::UIFontTextStyleHeadline }, self.mtm());
        util::ax_traits(&l, unsafe { objc2_ui_kit::UIAccessibilityTraitHeader });
        stack.addArrangedSubview(&l);
    }

    /// Texte libre (plusieurs lignes).
    pub fn text(&self, stack: &UIStackView, text: &str, style: &objc2_ui_kit::UIFontTextStyle) {
        let l = util::label(text, style, self.mtm());
        l.setNumberOfLines(0);
        stack.addArrangedSubview(&l);
    }
}

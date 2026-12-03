//! Réglages (spec 41, part iPad) : Apple Pencil, gestes, écriture, apparence, papier par
//! défaut, à propos. Lignes UIKit standard (interrupteurs `UISwitch`, menus déroulants) dans
//! une pile défilante : VoiceOver lit « libellé, interrupteur, activé ».

use std::cell::RefCell;

use dowze_note_ios_core::pencil::{HoldPref, SqueezePref, TapPref};
use dowze_note_ios_core::settings::{Appearance, IosPrefs};
use dowze_note_ios_core::theme::Token;
use nb_app::types::{PageSize, PaperKind};
use objc2::Message;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_foundation::NSArray;
use objc2_ui_kit::{UIBarButtonItem, UIBarButtonSystemItem, UIButton, UIButtonConfiguration, UIControlEvents, UILayoutConstraintAxis, UIMenuElement, UIResponder, UIScrollView, UIStackView, UIStackViewAlignment, UISwitch, UIView, UIViewController};

use super::theme;
use dowze_note_ios_core::l10n::{tk, t, t_args};
use super::util::{self, action, checked, menu, ns, ActionTarget};
use crate::app::state;

#[derive(Default)]
pub struct SettingsIvars {
    targets: RefCell<Vec<Retained<ActionTarget>>>,
    stack: RefCell<Option<Retained<UIStackView>>>,
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteSettingsController"]
    #[ivars = SettingsIvars]
    pub struct SettingsController;

    impl SettingsController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            self.setup();
        }
    }
);

/// Ligne : libellé + contrôle.
fn row(label: &str, control: &UIView, mtm: MainThreadMarker) -> Retained<UIStackView> {
    let l = util::label(label, unsafe { objc2_ui_kit::UIFontTextStyleBody }, mtm);
    l.setNumberOfLines(0);
    let views = NSArray::from_retained_slice(&[Retained::into_super(l), control.retain()]);
    let s = UIStackView::initWithArrangedSubviews(UIStackView::alloc(mtm), &views);
    s.setAxis(UILayoutConstraintAxis::Horizontal);
    s.setAlignment(UIStackViewAlignment::Center);
    s.setSpacing(12.0);
    s.setLayoutMarginsRelativeArrangement(true);
    s.setDirectionalLayoutMargins(objc2_ui_kit::NSDirectionalEdgeInsets { top: 10.0, leading: 16.0, bottom: 10.0, trailing: 16.0 });
    s.setBackgroundColor(Some(&theme::color(Token::Surface)));
    s.layer().setCornerRadius(10.0);
    s
}

impl SettingsController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SettingsIvars::default());
        unsafe { msg_send![super(this), init] }
    }

    fn setup(&self) {
        let mtm = self.mtm();
        self.setTitle(Some(&ns(&t("settings-title"))));
        let view = self.view().expect("vue");
        view.setBackgroundColor(Some(&theme::color(Token::Background)));
        let done = unsafe { UIBarButtonItem::initWithBarButtonSystemItem_target_action(UIBarButtonItem::alloc(mtm), UIBarButtonSystemItem::Done, None, None) };
        let w = Weak::from_retained(&self.retain());
        done.setPrimaryAction(Some(&action(tk("ios-common-ok"), None, mtm, move || {
            if let Some(vc) = w.load() {
                vc.dismissViewControllerAnimated_completion(true, None);
            }
        })));
        self.navigationItem().setRightBarButtonItem(Some(&done));

        let scroll = UIScrollView::new(mtm);
        view.addSubview(&scroll);
        util::pin_edges(&scroll, &view, 0.0);
        let stack = UIStackView::new(mtm);
        stack.setAxis(UILayoutConstraintAxis::Vertical);
        stack.setSpacing(8.0);
        stack.setTranslatesAutoresizingMaskIntoConstraints(false);
        scroll.addSubview(&stack);
        let g = scroll.contentLayoutGuide();
        let fg = scroll.frameLayoutGuide();
        util::activate(&[
            stack.topAnchor().constraintEqualToAnchor_constant(&g.topAnchor(), 16.0),
            stack.bottomAnchor().constraintEqualToAnchor_constant(&g.bottomAnchor(), -24.0),
            stack.leadingAnchor().constraintEqualToAnchor_constant(&fg.leadingAnchor(), 20.0),
            stack.trailingAnchor().constraintEqualToAnchor_constant(&fg.trailingAnchor(), -20.0),
        ]);
        *self.ivars().stack.borrow_mut() = Some(stack);
        self.rebuild();
        // Compte modifié (connexion, déconnexion, suppression) : section « Compte » à jour.
        let w = Weak::from_retained(&self.retain());
        let _ = state::observe(move |c| {
            if matches!(c, state::Change::Account) {
                if let Some(vc) = w.load() {
                    vc.rebuild();
                }
            }
        });
    }

    fn rebuild(&self) {
        let mtm = self.mtm();
        let Some(stack) = self.ivars().stack.borrow().clone() else { return };
        for v in stack.arrangedSubviews().iter() {
            v.removeFromSuperview();
        }
        self.ivars().targets.borrow_mut().clear();
        let p = state::prefs();
        let lib = state::with(|a| a.core.lib.prefs.clone()).unwrap_or_default();

        self.header(&stack, "Apple Pencil");
        self.switch(&stack, tk("ios-settings-dessiner-doigt"), p.draw_with_finger, |p, v| p.draw_with_finger = v);
        self.picker(
            &stack,
            tk("ios-settings-double-tap"),
            &[(tk("ios-settings-comme-reglages-systeme"), TapPref::FollowSystem), (tk("ios-settings-outil-actuel-gomme"), TapPref::ToggleEraser), (tk("ios-settings-outil-actuel-precedent"), TapPref::SwitchPrevious), (tk("ios-settings-palette-couleurs"), TapPref::ShowPalette), (tk("ios-settings-style-outil"), TapPref::ShowInkAttributes), (tk("ios-common-desactive"), TapPref::Off)],
            p.pencil_tap,
            |p, v| p.pencil_tap = v,
        );
        self.picker(
            &stack,
            tk("ios-settings-pression-breve-pencil-pro"),
            &[(tk("ios-settings-comme-reglages-systeme"), SqueezePref::FollowSystem), (tk("ios-common-palette"), SqueezePref::ShowPalette), (tk("ios-settings-outil-precedent"), SqueezePref::SwitchPrevious), (tk("ios-settings-outil-actuel-gomme"), SqueezePref::ToggleEraser), (tk("ios-common-desactive"), SqueezePref::Off)],
            p.pencil_squeeze,
            |p, v| p.pencil_squeeze = v,
        );
        self.picker(&stack, tk("ios-settings-pression-maintenue"), &[(tk("ios-settings-gomme-temporaire"), HoldPref::Eraser), (tk("ios-settings-outil-precedent-temporaire"), HoldPref::PreviousTool), (tk("ios-common-desactive"), HoldPref::Off)], p.pencil_hold, |p, v| p.pencil_hold = v);
        self.switch(&stack, tk("ios-settings-apercu-pointe-survol"), p.hover_preview, |p, v| p.hover_preview = v);
        self.switch(&stack, tk("ios-settings-scribble-zones-texte"), p.scribble, |p, v| p.scribble = v);

        self.header(&stack, tk("ios-settings-gestes"));
        self.switch(&stack, tk("ios-settings-toucher-deux-doigts-annuler"), p.tap_undo, |p, v| p.tap_undo = v);
        self.switch(&stack, tk("ios-settings-toucher-trois-doigts-retablir"), p.tap_redo, |p, v| p.tap_redo = v);

        self.header(&stack, tk("ios-common-ecriture"));
        self.lib_switch(&stack, tk("ios-settings-formes-parfaites-tracer-puis-maintenir"), lib.shape_detection, |l, v| l.shape_detection = v);
        self.lib_switch(&stack, tk("ios-settings-prediction-trait"), lib.prediction, |l, v| l.prediction = v);
        self.button(&stack, tk("ios-settings-reconnaissance-ecriture"), |vc| vc.push(&super::graph_ui::recognition_panel(vc.mtm())));

        self.header(&stack, tk("ios-settings-apparence"));
        self.picker(&stack, tk("ios-settings-theme"), &[(tk("ios-settings-systeme"), Appearance::System), (tk("ios-settings-clair"), Appearance::Light), (tk("ios-settings-sombre"), Appearance::Dark)], p.appearance, |p, v| p.appearance = v);

        self.header(&stack, tk("ios-settings-nouvelles-notes"));
        let papers = [(tk("ios-common-uni"), PaperKind::Blank), (tk("ios-common-ligne"), PaperKind::Lined), (tk("ios-common-quadrille"), PaperKind::Grid), (tk("ios-common-pointille"), PaperKind::Dotted)];
        self.lib_picker(&stack, tk("ios-common-papier"), &papers, lib.default_paper, |l, v| l.default_paper = v);
        let sizes = [(tk("ios-common-lettre-us"), PageSize::Letter), ("A4", PageSize::A4), (tk("ios-common-legal-us"), PageSize::Legal), ("A5", PageSize::A5)];
        self.lib_picker(&stack, tk("ios-settings-format"), &sizes, lib.default_page_size, |l, v| l.default_page_size = v);

        self.header(&stack, tk("ios-settings-synchronisation"));
        let sync = match state::dispatch(nb_app::api::Command::SyncStatus) {
            nb_app::api::Reply::Sync(r) => Some(r),
            _ => None,
        };
        let line = sync.as_ref().map(dowze_note_ios_core::sync_ui::status_line).unwrap_or_else(|| tk("ios-settings-indisponible").into());
        let l = util::label(&line, unsafe { objc2_ui_kit::UIFontTextStyleFootnote }, mtm);
        l.setNumberOfLines(0);
        stack.addArrangedSubview(&l);
        if sync.as_ref().is_some_and(|r| r.enabled) {
            self.button(&stack, tk("ios-settings-synchroniser-maintenant"), |vc| {
                state::dispatch(nb_app::api::Command::SyncFlush);
                vc.rebuild();
            });
        }

        self.header(&stack, &t("account-header"));
        let who = if crate::account::signed_in() { t_args("account-signed-in-as", &[("email", crate::account::email().into())]) } else { t("account-sign-in") };
        // Compte : connexion, déconnexion, suppression du compte, accord pour l'IA.
        self.button(&stack, &who, |vc| vc.push(&super::account_ui::account_panel(vc.mtm())));
        self.button(&stack, tk("ios-settings-abonnement"), |vc| vc.push(&super::billing_ui::billing_panel(vc.mtm())));
        self.button(&stack, tk("ios-common-calendrier"), |vc| vc.push(&super::calendar_ui::calendar_panel(vc.mtm())));

        self.header(&stack, tk("ios-common-bibliotheque"));
        self.button(&stack, tk("ios-settings-exporter-bibliotheque"), |vc| match state::dispatch(nb_app::api::Command::ExportLibrary) {
            nb_app::api::Reply::File(f) => super::share::share_file(vc, f, None),
            nb_app::api::Reply::Error { message } => util::alert(vc, tk("ios-common-export-impossible"), &message),
            _ => {}
        });
        self.button(&stack, tk("ios-settings-importer-notes-pdf-images-cartes"), |vc| super::share::present_import_picker(vc));

        self.header(&stack, tk("ios-settings-propos"));
        let engine = state::with(|a| a.pdf.engine_name()).unwrap_or_default();
        let info = util::label(&dowze_note_ios_core::l10n::t_args("ios-settings-about", &[("version", env!("CARGO_PKG_VERSION").into()), ("engine", engine.as_str().into())]), unsafe { objc2_ui_kit::UIFontTextStyleFootnote }, mtm);
        unsafe { info.setTextColor(Some(&theme::color(Token::TextDim))) };
        stack.addArrangedSubview(&info);
        let _ = mtm;
    }

    /// Pousse un panneau dans la pile des réglages.
    fn push(&self, vc: &objc2_ui_kit::UIViewController) {
        match self.navigationController() {
            Some(nav) => nav.pushViewController_animated(vc, true),
            None => super::features::present_sheet(self, vc),
        }
    }

    fn button(&self, stack: &UIStackView, title: &str, f: impl Fn(&SettingsController) + 'static) {
        let mtm = self.mtm();
        let w = Weak::from_retained(&self.retain());
        let cfg = UIButtonConfiguration::grayButtonConfiguration(mtm);
        cfg.setTitle(Some(&ns(title)));
        let act = action(title, None, mtm, move || {
            if let Some(vc) = w.load() {
                f(&vc);
            }
        });
        let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, Some(&act));
        stack.addArrangedSubview(&b);
    }

    fn header(&self, stack: &UIStackView, title: &str) {
        let l = util::label(title, unsafe { objc2_ui_kit::UIFontTextStyleHeadline }, self.mtm());
        util::ax_traits(&l, unsafe { objc2_ui_kit::UIAccessibilityTraitHeader });
        stack.addArrangedSubview(&l);
    }

    fn add_switch(&self, stack: &UIStackView, label: &str, on: bool, f: impl Fn(bool) + 'static) {
        let mtm = self.mtm();
        let sw = UISwitch::new(mtm);
        sw.setOn(on);
        sw.setOnTintColor(Some(&theme::color(Token::Accent)));
        let target = ActionTarget::new(mtm, move |sender: &AnyObject| {
            if let Some(s) = sender.downcast_ref::<UISwitch>() {
                f(s.isOn());
            }
        });
        unsafe { sw.addTarget_action_forControlEvents(Some(&target), ActionTarget::sel(), UIControlEvents::ValueChanged) };
        self.ivars().targets.borrow_mut().push(target);
        util::ax_label(&sw, label);
        stack.addArrangedSubview(&row(label, &sw, mtm));
    }

    fn switch(&self, stack: &UIStackView, label: &str, on: bool, set: fn(&mut IosPrefs, bool)) {
        self.add_switch(stack, label, on, move |v| state::update_prefs(|p| set(p, v)));
    }

    fn lib_switch(&self, stack: &UIStackView, label: &str, on: bool, set: fn(&mut nb_app::prefs::Prefs, bool)) {
        self.add_switch(stack, label, on, move |v| {
            state::with(|a| {
                set(&mut a.core.lib.prefs, v);
                a.core.lib.save_prefs();
                // Réglages de l'éditeur appliqués aux notes ouvertes.
                let (shape, pred) = (a.core.lib.prefs.shape_detection, a.core.lib.prefs.prediction);
                for e in a.core.editors.values_mut() {
                    e.shape_detection = shape;
                    e.prediction = pred;
                }
            });
        });
    }

    fn add_picker<T: Copy + PartialEq + 'static>(&self, stack: &UIStackView, label: &str, options: &[(&str, T)], current: T, f: impl Fn(T) + Clone + 'static) {
        let mtm = self.mtm();
        let weak = Weak::from_retained(&self.retain());
        let items: Vec<Retained<UIMenuElement>> = options
            .iter()
            .map(|(title, v)| {
                let (v, f, w) = (*v, f.clone(), weak.clone());
                Retained::into_super(checked(
                    action(title, None, mtm, move || {
                        f(v);
                        if let Some(vc) = w.load() {
                            vc.rebuild();
                        }
                    }),
                    current == v,
                ))
            })
            .collect();
        let cfg = UIButtonConfiguration::plainButtonConfiguration(mtm);
        let shown = options.iter().find(|(_, v)| *v == current).map(|(t, _)| *t).unwrap_or("");
        cfg.setTitle(Some(&ns(shown)));
        let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, None);
        b.setMenu(Some(&menu(label, items, mtm)));
        b.setShowsMenuAsPrimaryAction(true);
        b.setChangesSelectionAsPrimaryAction(false);
        util::ax_label(&b, label);
        util::ax_value(&b, shown);
        stack.addArrangedSubview(&row(label, &b, mtm));
    }

    fn picker<T: Copy + PartialEq + 'static>(&self, stack: &UIStackView, label: &str, options: &[(&str, T)], current: T, set: fn(&mut IosPrefs, T)) {
        self.add_picker(stack, label, options, current, move |v| state::update_prefs(|p| set(p, v)));
    }

    fn lib_picker<T: Copy + PartialEq + 'static>(&self, stack: &UIStackView, label: &str, options: &[(&str, T)], current: T, set: fn(&mut nb_app::prefs::Prefs, T)) {
        self.add_picker(stack, label, options, current, move |v| {
            state::with(|a| {
                set(&mut a.core.lib.prefs, v);
                a.core.lib.save_prefs();
            });
        });
    }
}

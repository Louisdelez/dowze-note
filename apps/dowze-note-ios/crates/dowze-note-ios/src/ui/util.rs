//! Aides UIKit : chaînes, symboles SF, actions à fermeture Rust, menus, boutons, contraintes,
//! accessibilité, alertes.

use dowze_note_ios_core::l10n::tk;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::CGFloat;
use objc2_foundation::{NSArray, NSString};
use objc2_ui_kit::{
    NSLayoutConstraint, UIAccessibilityTraits, UIAction, UIAlertAction, UIAlertActionStyle, UIAlertController, UIAlertControllerStyle, UIButton, UIButtonConfiguration, UIColor, UIFont, UIFontTextStyle, UIImage, UIImageSymbolConfiguration,
    UILabel, UIMenu, UIMenuElement, UIMenuElementAttributes, UIMenuElementState, UITextField, UIView, UIViewController,
};

/// `NSString` depuis `&str`.
pub fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

/// Symbole SF (système) ; `None` si le nom n'existe pas sur cette version d'iOS.
pub fn symbol(name: &str) -> Option<Retained<UIImage>> {
    UIImage::systemImageNamed(&ns(name))
}

/// Symbole SF à la taille d'un style de texte (suit Dynamic Type).
pub fn symbol_for(name: &str, style: &UIFontTextStyle) -> Option<Retained<UIImage>> {
    let cfg = UIImageSymbolConfiguration::configurationWithTextStyle(style);
    UIImage::systemImageNamed_withConfiguration(&ns(name), Some(&cfg))
}

/// `UIAction` dont le gestionnaire est une fermeture Rust.
pub fn action(title: &str, image: Option<&str>, mtm: MainThreadMarker, f: impl Fn() + 'static) -> Retained<UIAction> {
    let block = RcBlock::new(move |_a: NonNull<UIAction>| f());
    let img = image.and_then(symbol);
    // SAFETY : le bloc est copié par UIKit (propriété `copy`) et vit aussi longtemps que l'action.
    unsafe { UIAction::actionWithTitle_image_identifier_handler(&ns(title), img.as_deref(), None, RcBlock::as_ptr(&block), mtm) }
}

/// Action destructive (rouge).
pub fn destructive(a: Retained<UIAction>) -> Retained<UIAction> {
    a.setAttributes(UIMenuElementAttributes::Destructive);
    a
}

/// Action cochée.
pub fn checked(a: Retained<UIAction>, on: bool) -> Retained<UIAction> {
    a.setState(if on { UIMenuElementState::On } else { UIMenuElementState::Off });
    a
}

/// Action désactivée.
pub fn disabled(a: Retained<UIAction>) -> Retained<UIAction> {
    a.setAttributes(UIMenuElementAttributes::Disabled);
    a
}

/// Menu.
pub fn menu(title: &str, children: Vec<Retained<UIMenuElement>>, mtm: MainThreadMarker) -> Retained<UIMenu> {
    let arr = NSArray::from_retained_slice(&children);
    UIMenu::menuWithTitle_children(&ns(title), &arr, mtm)
}

/// Section en ligne d'un menu (séparateurs).
pub fn inline_menu(children: Vec<Retained<UIMenuElement>>, mtm: MainThreadMarker) -> Retained<UIMenu> {
    let arr = NSArray::from_retained_slice(&children);
    UIMenu::menuWithTitle_image_identifier_options_children(&ns(""), None, None, objc2_ui_kit::UIMenuOptions::DisplayInline, &arr, mtm)
}

/// Bouton à symbole avec action, libellé VoiceOver et grande cible tactile.
pub fn icon_button(symbol_name: &str, a11y: &str, mtm: MainThreadMarker, f: impl Fn() + 'static) -> Retained<UIButton> {
    let cfg = UIButtonConfiguration::plainButtonConfiguration(mtm);
    cfg.setImage(symbol_for(symbol_name, unsafe { objc2_ui_kit::UIFontTextStyleBody }).as_deref());
    let act = action(a11y, None, mtm, f);
    let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, Some(&act));
    ax_label(&b, a11y);
    b.setShowsLargeContentViewer(true);
    b.setLargeContentTitle(Some(&ns(a11y)));
    b.setTranslatesAutoresizingMaskIntoConstraints(false);
    b
}

/// Libellé qui suit Dynamic Type.
pub fn label(text: &str, style: &UIFontTextStyle, mtm: MainThreadMarker) -> Retained<UILabel> {
    let l = UILabel::new(mtm);
    l.setText(Some(&ns(text)));
    unsafe { l.setFont(Some(&UIFont::preferredFontForTextStyle(style))) };
    objc2_ui_kit::UIContentSizeCategoryAdjusting::setAdjustsFontForContentSizeCategory(&*l, true);
    l.setTranslatesAutoresizingMaskIntoConstraints(false);
    l
}

/// Accessibilité : libellé, indication, traits.
pub fn a11y(v: &NSObject, label: &str, hint: Option<&str>, traits: Option<UIAccessibilityTraits>) {
    ax_label(v, label);
    if let Some(h) = hint {
        ax_hint(v, h);
    }
    if let Some(t) = traits {
        ax_traits(v, t);
    }
}

fn mtm_now() -> MainThreadMarker {
    MainThreadMarker::new().expect("thread principal")
}

/// `accessibilityLabel`.
pub fn ax_label(o: &NSObject, s: &str) {
    use objc2_ui_kit::NSObjectUIAccessibility;
    o.setAccessibilityLabel(Some(&ns(s)), mtm_now());
}

/// `accessibilityHint`.
pub fn ax_hint(o: &NSObject, s: &str) {
    use objc2_ui_kit::NSObjectUIAccessibility;
    o.setAccessibilityHint(Some(&ns(s)), mtm_now());
}

/// `accessibilityValue`.
pub fn ax_value(o: &NSObject, s: &str) {
    use objc2_ui_kit::NSObjectUIAccessibility;
    o.setAccessibilityValue(Some(&ns(s)), mtm_now());
}

/// `accessibilityTraits`.
pub fn ax_traits(o: &NSObject, t: UIAccessibilityTraits) {
    use objc2_ui_kit::NSObjectUIAccessibility;
    o.setAccessibilityTraits(t, mtm_now());
}

/// `isAccessibilityElement`.
pub fn ax_element(o: &NSObject, on: bool) {
    use objc2_ui_kit::NSObjectUIAccessibility;
    o.setIsAccessibilityElement(on, mtm_now());
}

/// Conteneur sémantique (VoiceOver annonce le groupe).
pub fn ax_group(o: &NSObject) {
    use objc2_ui_kit::NSObjectUIAccessibilityContainer;
    o.setAccessibilityContainerType(objc2_ui_kit::UIAccessibilityContainerType::SemanticGroup, mtm_now());
}

/// Contraint `v` aux bords de `parent` (marges en pt).
pub fn pin_edges(v: &UIView, parent: &UIView, inset: CGFloat) {
    v.setTranslatesAutoresizingMaskIntoConstraints(false);
    let c = [
        v.leadingAnchor().constraintEqualToAnchor_constant(&parent.leadingAnchor(), inset),
        v.trailingAnchor().constraintEqualToAnchor_constant(&parent.trailingAnchor(), -inset),
        v.topAnchor().constraintEqualToAnchor_constant(&parent.topAnchor(), inset),
        v.bottomAnchor().constraintEqualToAnchor_constant(&parent.bottomAnchor(), -inset),
    ];
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&c), mtm_now());
}

/// Active des contraintes.
pub fn activate(c: &[Retained<NSLayoutConstraint>]) {
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(c), mtm_now());
}

/// Alerte simple (un bouton « OK »).
pub fn alert(vc: &UIViewController, title: &str, message: &str) {
    let mtm = MainThreadMarker::from(vc);
    let a = UIAlertController::alertControllerWithTitle_message_preferredStyle(Some(&ns(title)), Some(&ns(message)), UIAlertControllerStyle::Alert, mtm);
    a.addAction(&alert_action(tk("ios-common-ok"), UIAlertActionStyle::Default, mtm, || {}));
    vc.presentViewController_animated_completion(&a, true, None);
}

/// Confirmation (destructive) : `f` si l'utilisateur confirme.
pub fn confirm(vc: &UIViewController, title: &str, message: &str, ok: &str, f: impl Fn() + 'static) {
    let mtm = MainThreadMarker::from(vc);
    let a = UIAlertController::alertControllerWithTitle_message_preferredStyle(Some(&ns(title)), Some(&ns(message)), UIAlertControllerStyle::Alert, mtm);
    a.addAction(&alert_action(tk("ios-common-annuler"), UIAlertActionStyle::Cancel, mtm, || {}));
    a.addAction(&alert_action(ok, UIAlertActionStyle::Destructive, mtm, f));
    vc.presentViewController_animated_completion(&a, true, None);
}

/// Demande un texte (renommer, nouveau dossier) ; `f(texte)` si validé.
pub fn prompt(vc: &UIViewController, title: &str, initial: &str, ok: &str, f: impl Fn(String) + 'static) {
    let mtm = MainThreadMarker::from(vc);
    let a = UIAlertController::alertControllerWithTitle_message_preferredStyle(Some(&ns(title)), None, UIAlertControllerStyle::Alert, mtm);
    let init = ns(initial);
    let cfg = RcBlock::new(move |tf: NonNull<UITextField>| {
        let tf = unsafe { tf.as_ref() };
        tf.setText(Some(&init));
        tf.setClearButtonMode(objc2_ui_kit::UITextFieldViewMode::WhileEditing);
    });
    a.addTextFieldWithConfigurationHandler(Some(&cfg));
    let weak = objc2::rc::Weak::from_retained(&a);
    a.addAction(&alert_action(tk("ios-common-annuler"), UIAlertActionStyle::Cancel, mtm, || {}));
    a.addAction(&alert_action(ok, UIAlertActionStyle::Default, mtm, move || {
        let Some(a) = weak.load() else { return };
        let text = a.textFields().and_then(|t| t.firstObject()).and_then(|tf| tf.text()).map(|s| s.to_string()).unwrap_or_default();
        f(text);
    }));
    vc.presentViewController_animated_completion(&a, true, None);
}

fn alert_action(title: &str, style: UIAlertActionStyle, mtm: MainThreadMarker, f: impl Fn() + 'static) -> Retained<UIAlertAction> {
    let block = RcBlock::new(move |_a: NonNull<UIAlertAction>| f());
    UIAlertAction::actionWithTitle_style_handler(Some(&ns(title)), style, Some(&block), mtm)
}

/// `UIImage` depuis des octets PNG/JPEG.
pub fn image_png(bytes: &[u8]) -> Option<Retained<UIImage>> {
    let data = objc2_foundation::NSData::with_bytes(bytes);
    UIImage::imageWithData(&data)
}

/// Couleur `UIColor` depuis RVBA 0…1.
pub fn rgba(c: [f64; 4]) -> Retained<UIColor> {
    UIColor::colorWithRed_green_blue_alpha(c[0], c[1], c[2], c[3])
}

/// Couleur `0xRRGGBBAA` (format `nb-app`).
pub fn color_u32(v: u32) -> Retained<UIColor> {
    let f = |s: u32| ((v >> s) & 0xff) as f64 / 255.0;
    UIColor::colorWithRed_green_blue_alpha(f(24), f(16), f(8), f(0))
}

/// `UIColor` → `0xRRGGBBAA`.
pub fn u32_of_color(c: &UIColor) -> u32 {
    let (mut r, mut g, mut b, mut a): (CGFloat, CGFloat, CGFloat, CGFloat) = (0.0, 0.0, 0.0, 1.0);
    // SAFETY : pointeurs valides vers des CGFloat locaux.
    let ok = unsafe { c.getRed_green_blue_alpha(&mut r, &mut g, &mut b, &mut a) };
    if !ok {
        return 0x0000_00ff;
    }
    let q = |x: CGFloat| (x.clamp(0.0, 1.0) * 255.0).round() as u32;
    (q(r) << 24) | (q(g) << 16) | (q(b) << 8) | q(a)
}

/// Cible Objective-C dont l'action appelle une fermeture Rust (reconnaisseurs de gestes,
/// `UIControl`, `CADisplayLink`). **Non retenue** par UIKit : le propriétaire la garde.
pub struct TargetIvars {
    f: Box<dyn Fn(&AnyObject)>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteActionTarget"]
    #[ivars = TargetIvars]
    pub struct ActionTarget;

    impl ActionTarget {
        #[unsafe(method(invoke:))]
        fn invoke(&self, sender: &AnyObject) {
            (self.ivars().f)(sender);
        }
    }
);

impl ActionTarget {
    pub fn new(mtm: MainThreadMarker, f: impl Fn(&AnyObject) + 'static) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(TargetIvars { f: Box::new(f) });
        unsafe { msg_send![super(this), init] }
    }

    /// Sélecteur à donner à UIKit.
    pub fn sel() -> objc2::runtime::Sel {
        sel!(invoke:)
    }
}

/// Fait défiler la boucle d'exécution principale plus tard (après la mise en page).
pub fn on_main(f: impl FnOnce() + Send + 'static) {
    dispatch2::DispatchQueue::main().exec_async(f);
}

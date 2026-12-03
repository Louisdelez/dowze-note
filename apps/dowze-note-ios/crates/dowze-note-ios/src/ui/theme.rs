//! Couleurs dynamiques de Dowze Note (clair/sombre) et environnement de mise en page.

use std::ptr::NonNull;

use block2::RcBlock;
use dowze_note_ios_core::layout::{Env, Idiom, SizeClass};
use dowze_note_ios_core::theme::{rgba, Token};
use dowze_note_ios_core::{Insets, Size};
use objc2::rc::Retained;
use objc2_ui_kit::{UIColor, UITraitCollection, UITraitEnvironment, UIUserInterfaceIdiom, UIUserInterfaceSizeClass, UIUserInterfaceStyle, UIView};

use super::util;

/// `UIColor` qui suit le mode sombre.
pub fn color(token: Token) -> Retained<UIColor> {
    let light = util::rgba(rgba(token, false));
    let dark = util::rgba(rgba(token, true));
    let block = RcBlock::new(move |t: NonNull<UITraitCollection>| -> NonNull<UIColor> {
        let t = unsafe { t.as_ref() };
        let c = if unsafe { t.userInterfaceStyle() } == UIUserInterfaceStyle::Dark { &dark } else { &light };
        NonNull::from(&**c)
    });
    unsafe { UIColor::colorWithDynamicProvider(&block) }
}

/// Mode sombre effectif d'une vue.
pub fn is_dark(v: &UIView) -> bool {
    unsafe { v.traitCollection().userInterfaceStyle() == UIUserInterfaceStyle::Dark }
}

/// Facteur Dynamic Type : taille de la police « corps » ÷ 17 pt.
pub fn text_scale() -> f64 {
    let f = objc2_ui_kit::UIFont::preferredFontForTextStyle(unsafe { objc2_ui_kit::UIFontTextStyleBody });
    (unsafe { f.pointSize() }) / 17.0
}

/// Environnement de mise en page d'une vue (taille, classes de taille, zone sûre, Dynamic Type).
pub fn env_of(v: &UIView) -> Env {
    let t = v.traitCollection();
    let b = v.bounds();
    let s = v.safeAreaInsets();
    let idiom = match unsafe { t.userInterfaceIdiom() } {
        UIUserInterfaceIdiom::Phone => Idiom::Phone,
        UIUserInterfaceIdiom::Mac => Idiom::Mac,
        _ => Idiom::Pad,
    };
    let class = |c: UIUserInterfaceSizeClass| if c == UIUserInterfaceSizeClass::Compact { SizeClass::Compact } else { SizeClass::Regular };
    Env {
        idiom,
        size: Size::new(b.size.width, b.size.height),
        h_class: class(unsafe { t.horizontalSizeClass() }),
        v_class: class(unsafe { t.verticalSizeClass() }),
        safe: Insets::new(s.top, s.left, s.bottom, s.right),
        text_scale: text_scale(),
    }
}

//! Écrans du compte : connexion (lien par e-mail, Sign in with Apple), « Compte » des réglages
//! (serveur, déconnexion, suppression du compte avec délai de grâce, accord pour l'IA),
//! écran d'accord pour l'IA, signalement d'une réponse de l'IA.

use std::ptr::NonNull;

use block2::RcBlock;
use dowze_note_ios_core::consent::{self, AiFeature, Consent};
use dowze_note_ios_core::l10n::{t, t_args};
use dowze_note_ios_core::report::{Reason, Report, Target};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{msg_send, MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIAlertAction, UIAlertActionStyle, UIAlertController, UIAlertControllerStyle, UIControl, UIControlEvents, UIFontTextStyleCallout, UIFontTextStyleFootnote, UIView, UIViewController};

use super::list_panel::ListPanel;
use super::util::{self, ns};
use crate::account;
use crate::app::state::Change;

/// Date lisible (langue de l'interface).
fn date(ms: i64) -> String {
    nb_app::library::format_date(ms, nb_app::now_ms(), false)
}

fn alert_action(title: &str, style: UIAlertActionStyle, mtm: MainThreadMarker, f: impl Fn() + 'static) -> Retained<UIAlertAction> {
    let block = RcBlock::new(move |_a: NonNull<UIAlertAction>| f());
    UIAlertAction::actionWithTitle_style_handler(Some(&ns(title)), style, Some(&block), mtm)
}

// ===================================================================== connexion

/// Écran de connexion : serveur, lien par e-mail, Sign in with Apple.
pub fn sign_in_panel(mtm: MainThreadMarker) -> Retained<ListPanel> {
    let panel = ListPanel::new(mtm, &t("auth-title"), |p, stack| {
        if account::signed_in() {
            p.text(stack, &t_args("account-signed-in-as", &[("email", account::email().into())]), unsafe { UIFontTextStyleCallout });
            return;
        }
        p.text(stack, &t("auth-intro"), unsafe { UIFontTextStyleCallout });
        if let Some(at) = account::pending_deletion() {
            p.text(stack, &format!("{} {}", t_args("account-delete-scheduled", &[("date", date(at).into())]), t("account-delete-cancel-hint")), unsafe { UIFontTextStyleFootnote });
        }
        let w = p.weak();
        let server = account::server_label();
        p.row(stack, &t("auth-server"), &server, "server.rack", Some(Box::new(move || {
            let Some(vc) = w.load() else { return };
            let w2 = vc.weak();
            util::prompt(&vc, &t("auth-server"), &account::server_label(), &t("common-ok"), move |s| {
                if let Some(v) = w2.load() {
                    match account::set_server_url(&s) {
                        Ok(_) => v.reload(),
                        Err(k) => util::alert(&v, &t("auth-server"), &t(k)),
                    }
                }
            });
        })), None);
        // Bouton officiel « Continuer avec Apple » (classe obtenue par le runtime : la liaison
        // objc2 ne décrit que la version AppKit).
        let apple = apple_button(p.mtm());
        p.on(&apple, UIControlEvents::TouchUpInside, |b| account::sign_in_with_apple(MainThreadMarker::from(b.downcast_ref::<UIView>().expect("vue"))));
        util::ax_label(&apple, &t("auth-apple"));
        stack.addArrangedSubview(&apple);
        apple.heightAnchor().constraintEqualToConstant(48.0).setActive(true);
        p.text(stack, &t("auth-or"), unsafe { UIFontTextStyleFootnote });
        let w = p.weak();
        p.row(stack, &t("auth-send-link"), &account::email(), "envelope", Some(Box::new(move || {
            let Some(vc) = w.load() else { return };
            let w2 = vc.weak();
            util::prompt(&vc, &t("auth-email"), &account::email(), &t("auth-send-link"), move |email| {
                let w3 = w2.clone();
                let e = email.trim().to_owned();
                account::send_magic_link(&email, move |r| {
                    let Some(v) = w3.load() else { return };
                    match r {
                        Ok(()) => util::alert(&v, &t("auth-title"), &t_args("auth-link-sent", &[("email", e.as_str().into())])),
                        Err(m) => util::alert(&v, &t("auth-title"), &m),
                    }
                });
            });
        })), None);
    });
    panel.reload_on(|c| matches!(c, Change::Account));
    panel
}

/// `ASAuthorizationAppleIDButton` (type « Continuer », style selon l'apparence).
fn apple_button(mtm: MainThreadMarker) -> Retained<UIControl> {
    let dark = unsafe { objc2_ui_kit::UITraitCollection::currentTraitCollection().userInterfaceStyle() } == objc2_ui_kit::UIUserInterfaceStyle::Dark;
    if let Some(cls) = AnyClass::get(c"ASAuthorizationAppleIDButton") {
        // Type 1 = Continue ; style 0 = blanc, 2 = noir.
        let b: Option<Retained<AnyObject>> = unsafe { msg_send![cls, buttonWithType: 1isize, style: if dark { 0isize } else { 2isize }] };
        if let Some(c) = b.and_then(|b| b.downcast::<UIControl>().ok()) {
            return c;
        }
    }
    let cfg = objc2_ui_kit::UIButtonConfiguration::filledButtonConfiguration(mtm);
    cfg.setTitle(Some(&ns(&t("auth-apple"))));
    cfg.setImage(util::symbol("apple.logo").as_deref());
    cfg.setImagePadding(8.0);
    Retained::into_super(objc2_ui_kit::UIButton::buttonWithConfiguration_primaryAction(&cfg, None))
}

// ===================================================================== réglages › Compte

/// Panneau « Compte » des réglages.
pub fn account_panel(mtm: MainThreadMarker) -> Retained<ListPanel> {
    let panel = ListPanel::new(mtm, &t("account-header"), |p, stack| {
        if account::signed_in() {
            p.text(stack, &t_args("account-signed-in-as", &[("email", account::email().into())]), unsafe { UIFontTextStyleCallout });
            p.text(stack, &account::server_label(), unsafe { UIFontTextStyleFootnote });
        } else {
            p.text(stack, &t("account-signed-out"), unsafe { UIFontTextStyleCallout });
            if let Some(at) = account::pending_deletion() {
                p.text(stack, &format!("{} {}", t_args("account-delete-scheduled", &[("date", date(at).into())]), t("account-delete-cancel-hint")), unsafe { UIFontTextStyleFootnote });
            }
            let w = p.weak();
            let title = if account::pending_deletion().is_some() { t("account-delete-cancel") } else { t("account-sign-in") };
            p.row(stack, &title, "", "person.crop.circle", Some(Box::new(move || {
                if let Some(vc) = w.load() {
                    push_or_present(&vc, &sign_in_panel(vc.mtm()));
                }
            })), None);
        }
        // Accord pour l'IA.
        p.header(stack, &t("consent-settings"));
        let c = account::consent();
        let blocked = account::privacy().and_then(|pr| match consent::gate(&c, Some(&pr)) {
            consent::AiGate::Blocked(k) => Some(k),
            _ => None,
        });
        match blocked {
            Some(k) => p.text(stack, &t(k), unsafe { UIFontTextStyleFootnote }),
            None if c.valid() => {
                p.text(stack, &t_args("consent-on", &[("date", date(c.at_ms).into())]), unsafe { UIFontTextStyleFootnote });
                p.row(stack, &t("consent-withdraw"), "", "hand.raised", Some(Box::new(|| {
                    account::set_consent(&Consent::withdraw(nb_app::now_ms()));
                    crate::app::state::broadcast(&Change::Toast(t("consent-withdrawn")));
                })), None);
            }
            None => {
                p.text(stack, &t("consent-off"), unsafe { UIFontTextStyleFootnote });
                let w = p.weak();
                p.row(stack, &t("consent-grant"), "", "checkmark.shield", Some(Box::new(move || {
                    if let Some(vc) = w.load() {
                        account::ai_gate(&vc, AiFeature::Learn, || {});
                    }
                })), None);
            }
        }
        if account::signed_in() {
            p.header(stack, &t("account-header"));
            p.row(stack, &t("account-subscriptions"), "", "creditcard", Some(Box::new(|| {
                if let Some(mtm) = MainThreadMarker::new() {
                    crate::services::open_url("https://apps.apple.com/account/subscriptions", mtm);
                }
            })), None);
            let w = p.weak();
            p.row(stack, &t("account-sign-out"), "", "rectangle.portrait.and.arrow.right", Some(Box::new(move || {
                let Some(vc) = w.load() else { return };
                util::confirm(&vc, &t("account-sign-out-title"), &t("account-sign-out-message"), &t("account-sign-out"), account::sign_out);
            })), None);
            let w = p.weak();
            let del = p.row(stack, &t("account-delete"), "", "trash", Some(Box::new(move || {
                if let Some(vc) = w.load() {
                    confirm_delete(&vc);
                }
            })), None);
            if let Some(cfg) = del.configuration() {
                cfg.setBaseForegroundColor(Some(&objc2_ui_kit::UIColor::systemRedColor()));
                del.setConfiguration(Some(&cfg));
            }
        }
    });
    panel.reload_on(|c| matches!(c, Change::Account));
    panel
}

fn push_or_present(from: &UIViewController, vc: &UIViewController) {
    match from.navigationController() {
        Some(nav) => nav.pushViewController_animated(vc, true),
        None => super::features::present_sheet(from, vc),
    }
}

/// Confirmation de la suppression (délai de grâce affiché), puis résultat.
fn confirm_delete(vc: &ListPanel) {
    let mtm = vc.mtm();
    // Délai de grâce du serveur (`retention.deletion_grace_days`, 30 jours par défaut).
    let days = 30;
    let a = UIAlertController::alertControllerWithTitle_message_preferredStyle(Some(&ns(&t("account-delete-title"))), Some(&ns(&t_args("account-delete-message", &[("days", days.into())]))), UIAlertControllerStyle::Alert, mtm);
    a.addAction(&alert_action(&t("common-cancel"), UIAlertActionStyle::Cancel, mtm, || {}));
    let w = vc.weak();
    a.addAction(&alert_action(&t("account-delete-confirm"), UIAlertActionStyle::Destructive, mtm, move || {
        let w2 = w.clone();
        account::delete_account(move |r| {
            let Some(v) = w2.load() else { return };
            match r {
                Ok(at) => util::alert(&v, &t("account-delete-title"), &format!("{}\n\n{}", t_args("account-delete-scheduled", &[("date", date(at).into())]), t("account-delete-cancel-hint"))),
                Err(e) => util::alert(&v, &t("account-delete-title"), &t_args("account-delete-failed", &[("reason", e.into())])),
            }
            v.reload();
        });
    }));
    vc.presentViewController_animated_completion(&a, true, None);
}

// ===================================================================== accord pour l'IA

/// Écran d'accord avant le premier envoi à l'IA ; `then()` après acceptation.
pub fn present_consent(vc: &UIViewController, feature: AiFeature, minor: bool, then: impl Fn() + 'static) {
    let mtm = MainThreadMarker::from(vc);
    let body = if minor { format!("{}\n\n{}", t("consent-body-minor"), t("consent-body")) } else { t("consent-body") };
    let a = UIAlertController::alertControllerWithTitle_message_preferredStyle(Some(&ns(&t(consent::title_key(feature)))), Some(&ns(&body)), UIAlertControllerStyle::Alert, mtm);
    let then = std::rc::Rc::new(then);
    let accept = t(if minor { "consent-enable" } else { "consent-accept" });
    a.addAction(&alert_action(&accept, UIAlertActionStyle::Default, mtm, move || {
        let then = then.clone();
        if minor {
            account::enable_ai(move |ok| {
                if ok {
                    account::set_consent(&Consent::grant(nb_app::now_ms()));
                    then();
                } else {
                    crate::app::state::broadcast(&Change::Toast(t("consent-blocked-minor")));
                }
            });
        } else {
            account::set_consent(&Consent::grant(nb_app::now_ms()));
            then();
        }
    }));
    a.addAction(&alert_action(&t("consent-decline"), UIAlertActionStyle::Cancel, mtm, || {}));
    vc.presentViewController_animated_completion(&a, true, None);
}

// ===================================================================== signalement

/// « Signaler cette réponse » : motif (feuille d'actions), commentaire facultatif, envoi.
pub fn present_report(vc: &UIViewController, target: Target) {
    let mtm = MainThreadMarker::from(vc);
    let sheet = UIAlertController::alertControllerWithTitle_message_preferredStyle(Some(&ns(&t("report-title"))), None, UIAlertControllerStyle::ActionSheet, mtm);
    let from = objc2::rc::Weak::from_retained(&objc2::Message::retain(vc));
    for reason in Reason::ALL {
        let (target, from) = (target.clone(), from.clone());
        sheet.addAction(&alert_action(&t(reason.key()), UIAlertActionStyle::Default, mtm, move || {
            let Some(vc) = from.load() else { return };
            let target = target.clone();
            util::prompt(&vc, &t("report-comment"), "", &t("report-send"), move |comment| {
                account::report(Report::new(target.clone(), reason, &comment, nb_app::now_ms()));
            });
        }));
    }
    sheet.addAction(&alert_action(&t("common-cancel"), UIAlertActionStyle::Cancel, mtm, || {}));
    // iPad : la feuille d'actions s'ancre sur la vue appelante.
    if let (Some(pop), Some(v)) = (sheet.popoverPresentationController(), vc.view()) {
        pop.setSourceView(Some(&v));
        let b = v.bounds();
        pop.setSourceRect(objc2_core_foundation::CGRect::new(objc2_core_foundation::CGPoint::new(b.size.width / 2.0, b.size.height / 2.0), objc2_core_foundation::CGSize::new(1.0, 1.0)));
    }
    vc.presentViewController_animated_completion(&sheet, true, None);
}

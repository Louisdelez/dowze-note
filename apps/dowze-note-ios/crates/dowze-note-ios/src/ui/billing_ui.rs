//! Abonnement : section des réglages (offre, échéance, jauges, achat, restauration, gestion,
//! code) et feuilles d'incitation aux portes.

use dowze_note_ios_core::l10n::tk;
use dowze_note_ios_core::paywall::{PaywallButton, Sheet};
use nb_app::billing::gates::{Manage, RenewalLine};
use nb_app::billing::{BillingCommand, PurchaseState};
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_ui_kit::{UIAlertAction, UIAlertActionStyle, UIAlertController, UIAlertControllerStyle, UIViewController};

use super::list_panel::ListPanel;
use super::util::{self, ns};
use crate::app::state::{self, Change};
use crate::services;

/// Notes possédées (espace privé, corbeille comprise : même règle que le serveur).
pub fn owned_notes() -> i64 {
    state::with(|a| a.core.owned_note_count()).unwrap_or(0)
}

/// Date courte (« 14 nov. 2026 »).
pub fn date(ms: i64) -> String {
    nb_app::library::format_date(ms, nb_app::now_ms(), false)
}

fn renewal(r: &RenewalLine) -> String {
    match r {
        RenewalLine::Renews { at_ms } => dowze_note_ios_core::l10n::t_args("ios-billing-renews", &[("date", date(*at_ms).into())]),
        RenewalLine::Expires { at_ms } => dowze_note_ios_core::l10n::t_args("ios-billing-expires", &[("date", date(*at_ms).into())]),
        RenewalLine::Ends { at_ms } => dowze_note_ios_core::l10n::t_args("ios-billing-ends", &[("date", date(*at_ms).into())]),
        RenewalLine::TrialEnds { at_ms, days_left } => dowze_note_ios_core::l10n::t_args("ios-billing-trial-ends", &[("date", date(*at_ms).into()), ("days", (*days_left).into())]),
        RenewalLine::PaymentIssue { grace_until_ms } => dowze_note_ios_core::l10n::t_args("ios-billing-payment-issue", &[("date", date(*grace_until_ms).into())]),
        RenewalLine::None => String::new(),
    }
}

fn purchase_text(p: &PurchaseState) -> Option<String> {
    Some(match p {
        PurchaseState::Idle => return None,
        PurchaseState::Starting { .. } => tk("ios-billing-ouverture-app-store").into(),
        PurchaseState::Verifying => tk("ios-billing-verification-achat").into(),
        PurchaseState::Activating { .. } => tk("ios-billing-activation-abonnement").into(),
        PurchaseState::Pending => tk("ios-billing-achat-attente-autorisation").into(),
        PurchaseState::Failed { error } => dowze_note_ios_core::l10n::t_args("ios-billing-failed", &[("error", format!("{error:?}").into())]),
        PurchaseState::Succeeded { plan } => dowze_note_ios_core::l10n::t_args("ios-billing-welcome", &[("plan", plan.as_str().into())]),
    })
}


fn period_name(p: &str) -> &str {
    match p {
        "monthly" => "mensuel",
        "yearly" => "annuel",
        "once" => tk("ios-billing-vie"),
        p => p,
    }
}

/// Panneau « Abonnement » (réglages), rechargé à chaque changement.
pub fn billing_panel(mtm: MainThreadMarker) -> Retained<ListPanel> {
    let panel = ListPanel::new(mtm, tk("ios-billing-abonnement"), |p, stack| {
        let Some(v) = state::with(|a| a.core.billing_view(nb_app::now_ms())) else {
            p.text(stack, tk("ios-billing-abonnement-indisponible"), unsafe { objc2_ui_kit::UIFontTextStyleBody });
            return;
        };
        p.header(stack, &dowze_note_ios_core::l10n::t_args("ios-billing-plan", &[("plan", v.plan.plan_name.as_str().into())]));
        let r = renewal(&v.plan.renewal);
        if !r.is_empty() {
            p.text(stack, &r, unsafe { objc2_ui_kit::UIFontTextStyleSubheadline });
        }
        if let Some(n) = &v.plan.note_limit {
            p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-billing-note-limit", &[("used", n.used.into()), ("limit", n.limit.into())]), unsafe { objc2_ui_kit::UIFontTextStyleFootnote });
        }
        if let Some(ai) = &v.plan.ai_usage {
            let reset = match (ai.window.as_str(), ai.resets_at_ms) {
                ("monthly", Some(t)) => dowze_note_ios_core::l10n::t_args("ios-billing-resets", &[("date", date(t).into())]),
                ("lifetime", _) => tk("ios-billing-ne-se-reinitialise-jamais").into(),
                _ => String::new(),
            };
            p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-billing-ai-usage", &[("percent", ai.percent.into()), ("reset", reset.as_str().into())]), unsafe { objc2_ui_kit::UIFontTextStyleFootnote });
        }
        if let Some(t) = purchase_text(&v.purchase) {
            p.text(stack, &t, unsafe { objc2_ui_kit::UIFontTextStyleCallout });
            if matches!(v.purchase, PurchaseState::Failed { .. } | PurchaseState::Succeeded { .. }) {
                p.row(stack, tk("ios-common-ok"), "", "checkmark", Some(Box::new(|| {
                    services::billing(BillingCommand::Dismiss);
                })), None);
            }
        }
        if v.plan.org_inactive {
            p.text(stack, tk("ios-billing-abonnement-votre-organisation-n-est"), unsafe { objc2_ui_kit::UIFontTextStyleCallout });
        }
        if v.can_purchase {
            p.header(stack, tk("ios-billing-offres"));
            for pv in &v.products {
                let prod = pv.product.clone();
                let price = prod.display_price.clone().unwrap_or_else(|| tk("ios-billing-prix-indisponible").into());
                let title = format!("{} · {}", pv.plan_name, period_name(&prod.period));
                let sub = if pv.current { dowze_note_ios_core::l10n::t_args("ios-billing-current", &[("price", price.as_str().into())]) } else { price };
                p.row(stack, &title, &sub, if pv.current { "checkmark.seal.fill" } else { "cart" }, Some(Box::new(move || {
                    services::billing(BillingCommand::BeginPurchase { plan: prod.plan.clone(), period: prod.period.clone() });
                })), None);
            }
        }
        if v.can_restore {
            p.row(stack, tk("ios-billing-restaurer-achats"), "", "arrow.clockwise", Some(Box::new(|| {
                services::billing(BillingCommand::Restore);
            })), None);
        }
        match v.plan.manage {
            Manage::AppStore | Manage::Portal | Manage::PlayStore => {
                let sub = if matches!(v.plan.manage, Manage::AppStore) { tk("ios-billing-gere-par-apple") } else { "" };
                p.row(stack, tk("ios-billing-gerer-abonnement"), sub, "gearshape", Some(Box::new(|| {
                    services::billing(BillingCommand::Manage { action: None });
                })), None);
            }
            Manage::ContactAdmin => p.text(stack, tk("ios-billing-abonnement-gere-par-votre-organisation"), unsafe { objc2_ui_kit::UIFontTextStyleFootnote }),
            Manage::None => {}
        }
        let weak = p.weak();
        p.row(stack, tk("ios-billing-utiliser-code"), "", "giftcard", Some(Box::new(move || {
            let Some(p) = weak.load() else { return };
            util::prompt(&p, tk("ios-billing-code-offre"), "", tk("ios-billing-valider"), |code| {
                if !code.trim().is_empty() {
                    services::billing(BillingCommand::RedeemCode { code: code.trim().to_owned() });
                }
            });
        })), None);
        p.row(stack, tk("ios-billing-actualiser"), "", "arrow.triangle.2.circlepath", Some(Box::new(|| {
            services::billing(BillingCommand::Refresh);
        })), None);
    });
    panel.reload_on(|c| matches!(c, Change::Billing));
    panel
}

/// Feuille d'incitation : « Voir les offres » (panneau d'abonnement), « Restaurer », « OK ».
pub fn present_paywall(vc: &UIViewController, s: &Sheet) {
    let mtm = MainThreadMarker::from(vc);
    let a = UIAlertController::alertControllerWithTitle_message_preferredStyle(Some(&ns(&s.title)), Some(&ns(&s.message)), UIAlertControllerStyle::Alert, mtm);
    let from = objc2::rc::Weak::from_retained(&objc2::Message::retain(vc));
    for b in &s.buttons {
        let (title, style) = match b {
            PaywallButton::Upgrade => (s.upgrade_label(), UIAlertActionStyle::Default),
            PaywallButton::Restore => (tk("ios-billing-restaurer-achats").to_owned(), UIAlertActionStyle::Default),
            PaywallButton::Ok => (tk("ios-common-ok").to_owned(), UIAlertActionStyle::Cancel),
        };
        let b = *b;
        let from = from.clone();
        let block = block2::RcBlock::new(move |_a: std::ptr::NonNull<UIAlertAction>| match b {
            PaywallButton::Upgrade => {
                if let Some(vc) = from.load() {
                    let panel = billing_panel(MainThreadMarker::from(&*vc));
                    super::features::present_sheet(&vc, &panel);
                }
            }
            PaywallButton::Restore => {
                services::billing(BillingCommand::Restore);
            }
            PaywallButton::Ok => {}
        });
        a.addAction(&UIAlertAction::actionWithTitle_style_handler(Some(&ns(&title)), style, Some(&block), mtm));
    }
    if !s.buttons.contains(&PaywallButton::Ok) {
        let block = block2::RcBlock::new(|_a: std::ptr::NonNull<UIAlertAction>| {});
        a.addAction(&UIAlertAction::actionWithTitle_style_handler(Some(&ns(tk("ios-billing-plus-tard"))), UIAlertActionStyle::Cancel, Some(&block), mtm));
    }
    vc.presentViewController_animated_completion(&a, true, None);
}

//! Abonnement et droits (`nb_app::billing`, écrans 43 et 52) côté Web :
//!
//! * droits relus au démarrage et après chaque retour de paiement (`GET /v1/me/entitlements`),
//!   gardés hors ligne (réglage `billing.entitlements`) ;
//! * achat par **Stripe Checkout** : le serveur donne l'URL de paiement (`POST
//!   /v1/billing/checkout`), la page y part ; le retour se fait sur une **route https de l'app**
//!   (`<app>/billing/success?session_id=…` ou `<app>/billing/cancel`, réglée côté serveur par
//!   `DOWZE_NOTE_BILLING_RETURN_URL=<app>/billing`) : les pages `billing/success/` et
//!   `billing/cancel/` de `dist/` renvoient vers l'app avec `?billing=…`, traité par
//!   [`handle_return`] → `BillingCommand::StripeReturned` (relecture des droits jusqu'à
//!   l'activation) ;
//! * gestion de l'abonnement : portail Stripe (`POST /v1/billing/portal`) ;
//! * portes (`check(Gate)`) : création de notes, chat, Learn, transcription ; un refus du serveur
//!   (`403 capability_required`, `quota_exceeded`…) ouvre la même incitation.
//!
//! Sans compte (usage local), aucune porte : tout reste permis sur l'appareil.

use std::cell::RefCell;

use dioxus::prelude::*;
use nb_app::billing::{BillingCommand, BillingController, BillingReply, Decision, Gate, Paywall, Product, PurchaseState, StoreKind};
use nb_app::billing::gates::RenewalLine;

use crate::core::{self, with};
use crate::ui::{use_rev, Icon};

thread_local! {
    static BILLING: RefCell<Option<BillingController>> = const { RefCell::new(None) };
    /// Incitation affichée.
    static PAYWALL: RefCell<Option<Decision>> = const { RefCell::new(None) };
    static STARTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn with_billing<R>(f: impl FnOnce(&mut BillingController, &nb_app::store::Client) -> R) -> Option<R> {
    core::try_with(|c| {
        BILLING.with(|b| {
            let mut b = b.borrow_mut();
            let b = b.get_or_insert_with(|| BillingController::load(&c.lib.store));
            f(b, &c.lib.store)
        })
    })
}

fn dispatch(cmd: BillingCommand) -> Option<BillingReply> {
    let r = with_billing(|b, s| b.dispatch(s, cmd, nb_app::now_ms()));
    pump();
    match &r {
        Some(BillingReply::OpenUrl { url }) => {
            let _ = crate::util::window().location().assign(url);
        }
        Some(BillingReply::ContactAdmin) => core::toast(crate::util::t("web-billing-contactez-administrateur-organisation")),
        Some(BillingReply::Error { message }) if !message.is_empty() => core::toast(format!("Abonnement : {message}")),
        _ => {}
    }
    core::refresh();
    r
}

/// Requêtes du contrôleur → serveur → réponses.
fn pump() {
    let reqs = with_billing(|b, _| b.take_requests()).unwrap_or_default();
    for r in reqs {
        wasm_bindgen_futures::spawn_local(async move {
            let body = r.body.as_deref().and_then(|b| serde_json::from_slice(b).ok());
            let (status, v) = crate::net::api(&r.method, &r.path, body).await.unwrap_or((0, serde_json::Value::Null));
            dispatch(BillingCommand::HttpResponse { id: r.id, status, body: serde_json::to_vec(&v).unwrap_or_default() });
        });
    }
}

/// Démarrage et changement de compte : magasin Stripe, catalogue, droits.
pub fn install() {
    let signed = crate::net::account().is_some_and(|(_, t)| !t.is_empty());
    dispatch(BillingCommand::SetServerEnabled { enabled: signed });
    if !signed {
        return;
    }
    STARTED.with(|s| s.set(true));
    wasm_bindgen_futures::spawn_local(async {
        let Some((200, v)) = crate::net::api("GET", "/v1/billing/plans", None).await else { return };
        let mut products = Vec::new();
        for p in v["items"].as_array().cloned().unwrap_or_default() {
            let plan = p["plan"].as_str().unwrap_or_default().to_string();
            let periods: Vec<serde_json::Value> = match &p["periods"] {
                serde_json::Value::Array(a) => a.clone(),
                serde_json::Value::Object(m) => m.iter().map(|(k, v)| serde_json::json!({ "period": k, "price": v })).collect(),
                _ => Vec::new(),
            };
            for per in periods {
                let period = per["period"].as_str().unwrap_or_default().to_string();
                let price = match (&per["price"], per["currency"].as_str()) {
                    (serde_json::Value::Number(n), cur) => n.as_f64().map(|x| money(x, cur.unwrap_or(""))),
                    (serde_json::Value::String(s), _) => Some(s.clone()),
                    _ => None,
                };
                if !plan.is_empty() && !period.is_empty() {
                    products.push(Product { product_id: String::new(), plan: plan.clone(), period, display_price: price });
                }
            }
        }
        dispatch(BillingCommand::SetStore { store: StoreKind::Stripe, products });
    });
}

/// Prix affiché (« 5 € / mois » sans la période : « 5,00 € »).
fn money(x: f64, cur: &str) -> String {
    let n = format!("{x:.2}").replace('.', ",");
    match cur.to_ascii_uppercase().as_str() {
        "EUR" => format!("{n} €"),
        "USD" => format!("{n} $"),
        "" => n,
        c => format!("{n} {c}"),
    }
}

/// Retour de Stripe (`?billing=success|cancel`, posé par les pages `billing/*` de l'app).
pub fn handle_return() {
    let url = crate::util::window().location().href().unwrap_or_default();
    let Some(kind) = crate::util::query_value("billing") else { return };
    crate::util::clean_query();
    // Le contrôleur reconnaît « cancel » ; « success » relit les droits jusqu'à l'activation.
    let tag = if kind == "cancel" { format!("{url}#cancel") } else { url };
    dispatch(BillingCommand::StripeReturned { url: tag });
    if kind != "cancel" {
        with(|c| c.ui.open_modal(nb_app::ui_state::Modal::Settings(nb_app::ui_state::SettingsSection::Account)));
        // Relecture des droits jusqu'à l'activation (webhook du prestataire reçu par le serveur).
        wasm_bindgen_futures::spawn_local(async {
            for _ in 0..30 {
                crate::util::sleep_ms(2000).await;
                let activating = with_billing(|b, _| matches!(b.view(0, nb_app::now_ms()).purchase, PurchaseState::Activating { .. })).unwrap_or(false);
                if !activating {
                    break;
                }
                dispatch(BillingCommand::Refresh);
            }
        });
    }
}

fn owned_notes() -> i64 {
    core::try_with(|c| nb_app::store::LibraryStore::notes(&c.lib.store, &Default::default(), Default::default()).map(|v| v.iter().filter(|n| n.deleted_at.is_none()).count() as i64).unwrap_or(0)).unwrap_or(0)
}

/// Porte : vrai si l'action est permise ; sinon l'incitation s'affiche (ou un message si l'entrée
/// est masquée par l'organisation). Sans compte : toujours permis.
pub fn allow(gate: Gate) -> bool {
    if !STARTED.with(|s| s.get()) {
        return true;
    }
    match with_billing(|b, _| b.check(&gate)).unwrap_or(Decision::Allowed) {
        Decision::Allowed => true,
        Decision::Hidden => {
            core::toast(crate::util::t("web-billing-fonction-desactivee-organisation"));
            false
        }
        d => {
            PAYWALL.with(|p| *p.borrow_mut() = Some(d));
            core::refresh();
            false
        }
    }
}

/// Création de `count` notes.
pub fn allow_new_notes(count: i64) -> bool {
    if !STARTED.with(|s| s.get()) {
        return true;
    }
    allow(Gate::CreateNotes { count, owned: owned_notes() })
}

/// Refus du serveur → incitation (vrai si elle est affichée).
pub fn paywall_from_response(status: u16, body: &serde_json::Value) -> bool {
    let raw = serde_json::to_vec(body).unwrap_or_default();
    match with_billing(|b, _| b.from_error(status, &raw)).flatten() {
        Some(Decision::Allowed) | None => false,
        Some(Decision::Hidden) => {
            core::toast(crate::util::t("web-billing-fonction-desactivee-organisation"));
            true
        }
        Some(d) => {
            PAYWALL.with(|p| *p.borrow_mut() = Some(d));
            dispatch(BillingCommand::Refresh);
            true
        }
    }
}

/// Mesures et tests (`dowzeNote.billing()`).
pub fn expose_hooks() {
    let f = wasm_bindgen::closure::Closure::<dyn Fn() -> String>::new(|| {
        let owned = owned_notes();
        let v = with_billing(|b, _| b.view(owned, nb_app::now_ms()));
        serde_json::json!({ "view": v, "paywall": PAYWALL.with(|p| p.borrow().clone()), "started": STARTED.with(|s| s.get()) }).to_string()
    });
    crate::util::expose("billing", f.as_ref());
    f.forget();
    let b = wasm_bindgen::closure::Closure::<dyn Fn(String, String)>::new(|plan: String, period: String| {
        dispatch(BillingCommand::BeginPurchase { plan, period });
    });
    crate::util::expose("buy", b.as_ref());
    b.forget();
}

fn date(ms: i64) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    d.to_locale_date_string("fr-FR", &wasm_bindgen::JsValue::UNDEFINED).as_string().unwrap_or_default()
}

fn paywall_text(p: &Paywall) -> (String, String) {
    match p {
        Paywall::NoteLimit { limit, allowed } => ({crate::util::t("web-billing-limite-notes-atteinte")}.into(), if *allowed > 0 { crate::util::tn("web-billing-offre-permet-notes-vous", &[("limit", crate::util::Arg::from(*limit)), ("allowed", crate::util::Arg::from(*allowed))]) } else { crate::util::tn("web-billing-offre-permet-notes-passez", &[("limit", crate::util::Arg::from(*limit))]) }),
        Paywall::RecoverBlocked { limit } => ({crate::util::t("web-billing-restauration-impossible")}.into(), {crate::util::tn("web-billing-offre-permet-notes", &[("limit", crate::util::Arg::from(*limit))])}),
        Paywall::Capability { capability } => (
            {crate::util::t("web-billing-fonction-offre-superieure")}.into(),
            match capability.as_str() {
                "ai_chat" => {crate::util::t("web-billing-chat-avec-notes-fait")}.into(),
                "ai_summaries" => {crate::util::t("web-billing-syntheses-ia-font-partie")}.into(),
                "ai_study" => {crate::util::t("web-billing-quiz-fiches-ia-font")}.into(),
                "transcription" | "live_transcription" => {crate::util::t("web-billing-transcription-fait-partie-offre")}.into(),
                "math_convert" => {crate::util::t("web-billing-conversion-maths-fait-partie")}.into(),
                c => {crate::util::tf("web-billing-fonction-fait-partie-offre", &[("c", c.to_string())])},
            },
        ),
        Paywall::Quota { window, resets_at_ms, .. } => (
            {crate::util::t("web-billing-quota-atteint")}.into(),
            match (window.as_str(), resets_at_ms) {
                ("lifetime", _) => {crate::util::t("web-billing-vous-avez-utilise-tout")}.into(),
                (_, Some(t)) => {crate::util::tf("web-billing-quota-se-reinitialise", &[("v0", format!("{}", date(*t)))])},
                _ => {crate::util::t("web-billing-quota-epuise-periode")}.into(),
            },
        ),
        Paywall::HistoryLocked { unlocked_days } => ({crate::util::t("web-billing-historique-limite")}.into(), {crate::util::tn("web-billing-offre-garde-jours-historique", &[("unlocked_days", crate::util::Arg::from(*unlocked_days))])}),
        Paywall::FlashcardLimit { remaining } => ({crate::util::t("web-billing-limite-cartes")}.into(), {crate::util::tn("web-billing-vous-pouvez-encore-importer", &[("remaining", crate::util::Arg::from(*remaining))])}),
    }
}

/// Offre payante à proposer : la première du catalogue (mensuelle d'abord).
fn upgrade_product() -> Option<Product> {
    let v = with_billing(|b, _| b.view(0, nb_app::now_ms()))?;
    let mut p: Vec<Product> = v.products.into_iter().map(|p| p.product).filter(|p| p.plan != "free").collect();
    p.sort_by_key(|x| (x.period != "monthly", x.period != "yearly"));
    p.into_iter().next()
}

/// Incitation (modale).
/// Incitation affichée.
pub fn paywall_open() -> bool {
    PAYWALL.with(|p| p.borrow().is_some())
}

#[component]
pub fn PaywallHost() -> Element {
    let _ = use_rev();
    let Some(Decision::Paywall { paywall, contact_admin, upgrade }) = PAYWALL.with(|p| p.borrow().clone()) else { return rsx! {} };
    let (title, text) = paywall_text(&paywall);
    let product = upgrade_product();
    let close = move |_| {
        PAYWALL.with(|p| *p.borrow_mut() = None);
        core::refresh();
    };
    use_hook(|| crate::util::focus_later("paywall-primary"));
    rsx! {
        div { class: "scrim", onclick: close }
            div { id: "paywall-dialog", class: "modal paywall", role: "dialog", "aria-modal": "true", "aria-labelledby": "paywall-title",
                onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { e.stop_propagation(); PAYWALL.with(|p| *p.borrow_mut() = None); core::refresh(); } else { crate::a11y::trap(&e, "paywall-dialog"); } },
                div { class: "pm-head", h2 { id: "paywall-title", "{title}" } div { class: "grow" } button { class: "icon-btn", "aria-label": crate::util::t("web-billing-fermer"), onclick: close, Icon { name: "x" } } }
                p { "{text}" }
                if contact_admin {
                    p { class: "dim small", {crate::util::t("web-billing-organisation-gere-abonnement-contactez")} }
                    div { class: "modal-actions", button { id: "paywall-primary", class: "btn", onclick: close, {crate::util::t("web-billing-compris")} } }
                } else if upgrade {
                    div { class: "modal-actions",
                        button { class: "btn", onclick: close, {nb_app::i18n::t("common-later")} }
                        if let Some(p) = product {
                            button { id: "paywall-primary", class: "btn primary", onclick: move |_| { PAYWALL.with(|x| *x.borrow_mut() = None); dispatch(BillingCommand::BeginPurchase { plan: p.plan.clone(), period: p.period.clone() }); },
                                Icon { name: "sparkles" } span { {crate::util::tf("web-billing-passer", &[("plan", p.plan.to_string())])} } if let Some(pr) = p.display_price.clone() { span { " · {pr}" } }
                            }
                        } else {
                            button { id: "paywall-primary", class: "btn primary", onclick: move |_| { PAYWALL.with(|x| *x.borrow_mut() = None); with(|c| c.ui.open_modal(nb_app::ui_state::Modal::Settings(nb_app::ui_state::SettingsSection::Account))); core::refresh(); }, {crate::util::t("web-billing-voir-offres")} }
                        }
                    }
                } else {
                    div { class: "modal-actions", button { id: "paywall-primary", class: "btn", onclick: close, {crate::util::t("web-billing-compris")} } }
                }
            }
    }
}

/// Carte « Abonnement » des réglages (compte connecté).
#[component]
pub fn PlanCard() -> Element {
    let _ = use_rev();
    if !STARTED.with(|s| s.get()) {
        return rsx! {};
    }
    let owned = owned_notes();
    let Some(v) = with_billing(|b, _| b.view(owned, nb_app::now_ms())) else { return rsx! {} };
    let p = v.plan.clone();
    let mut code = use_signal(String::new);
    let renewal = match p.renewal {
        RenewalLine::Renews { at_ms } => {crate::util::tf("web-billing-renouvellement-automatique", &[("v0", format!("{}", date(at_ms)))])},
        RenewalLine::Expires { at_ms } => {crate::util::tf("web-billing-expire", &[("v0", format!("{}", date(at_ms)))])},
        RenewalLine::Ends { at_ms } => {crate::util::tf("web-billing-se-termine", &[("v0", format!("{}", date(at_ms)))])},
        RenewalLine::TrialEnds { at_ms, days_left } => {crate::util::tf("web-billing-essai-se-termine-j", &[("v0", format!("{}", date(at_ms))), ("days_left", days_left.to_string())])},
        RenewalLine::PaymentIssue { grace_until_ms } => {crate::util::tf("web-billing-paiement-refuse-mettez-jour", &[("v0", format!("{}", date(grace_until_ms)))])},
        RenewalLine::None => String::new(),
    };
    let purchase = match &v.purchase {
        PurchaseState::Starting { .. } => Some({crate::util::t("web-billing-ouverture-paiement")}.to_string()),
        PurchaseState::Verifying | PurchaseState::Activating { .. } => Some({crate::util::t("web-billing-activation-abonnement")}.to_string()),
        PurchaseState::Pending => Some({crate::util::t("web-billing-paiement-attente")}.to_string()),
        PurchaseState::Failed { error } => Some(crate::util::tf("web-billing-achat-impossible", &[("error", format!("{:?}", error))])),
        PurchaseState::Succeeded { plan } => Some(crate::util::tf("web-billing-abonnement-actif-merci", &[("plan", plan.to_string())])),
        PurchaseState::Idle => None,
    };
    rsx! {
        div { class: "card", id: "plan-card",
            h3 { {crate::util::t("web-billing-abonnement")} }
            div { class: "row",
                span { class: "grow", strong { "{p.plan_name}" } if p.paid { span { class: "chip small", {crate::util::t("web-billing-payant")} } } }
                if p.manage == nb_app::billing::gates::Manage::Portal {
                    button { class: "btn small", onclick: move |_| { dispatch(BillingCommand::Manage { action: None }); }, Icon { name: "settings" } span { {crate::util::t("web-billing-gerer-abonnement")} } }
                }
            }
            if !renewal.is_empty() { p { class: "small dim", "{renewal}" } }
            if let Some(n) = p.note_limit.clone() {
                div { class: "gauge", span { class: "small", "Notes · {n.used}/{n.limit}" } progress { max: "100", value: "{n.percent}" } }
            }
            if let Some(a) = p.ai_usage.clone() {
                div { class: "gauge", span { class: "small", {crate::util::tf("web-billing-utilisation-ia", &[("percent", a.percent.to_string())])} } progress { max: "100", value: "{a.percent}" } }
            }
            if let Some(s) = purchase { p { class: "small", role: "status", "{s}" } }
            if v.can_purchase && !p.paid {
                div { class: "plans",
                    for pr in v.products.iter().filter(|x| x.product.plan != "free").cloned() {
                        button { key: "{pr.product.plan}-{pr.product.period}", class: "btn", disabled: pr.current,
                            onclick: { let pl = pr.product.plan.clone(); let pe = pr.product.period.clone(); move |_| { dispatch(BillingCommand::BeginPurchase { plan: pl.clone(), period: pe.clone() }); } },
                            span { "{pr.product.plan} · " if pr.product.period == "yearly" { "annuel" } else if pr.product.period == "monthly" { "mensuel" } else { "{pr.product.period}" } }
                            if let Some(price) = pr.product.display_price.clone() { span { class: "dim", " · {price}" } }
                        }
                    }
                }
            }
            div { class: "row",
                input { r#type: "text", placeholder: crate::util::t("web-billing-code-cadeau-ou-promotionnel"), "aria-label": crate::util::t("web-billing-code-cadeau-ou-promotionnel"), value: "{code}", oninput: move |e: FormEvent| code.set(e.value()) }
                button { class: "btn small", disabled: code().trim().is_empty(), onclick: move |_| { dispatch(BillingCommand::RedeemCode { code: code().trim().to_string() }); code.set(String::new()); }, {crate::util::t("web-billing-utiliser")} }
                button { class: "btn small", onclick: move |_| { dispatch(BillingCommand::Refresh); }, {crate::util::t("web-billing-actualiser")} }
            }
        }
    }
}

//! Stripe (web et desktop) : Checkout, portail client, changement d'offre au prorata,
//! résiliation et reprise, nombre de sièges des organisations, webhooks signés et idempotents.
//!
//! Le secret (`DOWZE_NOTE_STRIPE_SECRET_KEY`) et le secret de signature des webhooks
//! (`DOWZE_NOTE_STRIPE_WEBHOOK_SECRET`) viennent uniquement de l'environnement ; les prix de
//! `DOWZE_NOTE_STRIPE_PRICES` (`plan:période=price_…`). `DOWZE_NOTE_STRIPE_API_BASE` sert aux essais.
//!
//! Événements traités (le prestataire factice des tests émet le même format) :
//!
//! | Événement | Effet |
//! |---|---|
//! | `checkout.session.completed` | client mémorisé ; abonnement (ou achat unique, `mode: payment`) octroyé |
//! | `customer.subscription.created` / `.updated` | état, échéance, offre (prix → plan), sièges ; `past_due` → délai de grâce (`DOWZE_NOTE_BILLING_GRACE_DAYS`, 7 j) ; `cancel_at_period_end` → `cancelled` jusqu'à l'échéance |
//! | `customer.subscription.deleted` | `expired` |
//! | `invoice.payment_failed` | délai de grâce ouvert (sans le prolonger) |
//! | `invoice.paid` / `.payment_succeeded` | retour à `active`, nouvelle échéance |
//! | `charge.refunded` (remboursement total) | `refunded` : accès retiré tout de suite |
//!
//! Les événements arrivent dans le désordre : un événement plus ancien (`created`) que le
//! dernier appliqué à l'octroi est ignoré.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::{find, transition, upsert, GrantInput, Subject};
use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::JsonBody;
use crate::AppState;

/// Réglages Stripe.
#[derive(Clone, Debug)]
pub struct StripeSettings {
    /// Clé secrète.
    pub secret_key: String,
    /// Base de l'API.
    pub api_base: String,
    /// `plan:période` → prix.
    pub prices: BTreeMap<String, String>,
    /// Retour après paiement.
    pub success_url: String,
    /// Retour après abandon.
    pub cancel_url: String,
    /// Retour du portail.
    pub portal_return_url: String,
}

impl StripeSettings {
    /// Depuis la configuration ; `None` sans clé secrète.
    pub fn from_config(cfg: &crate::config::Config) -> Option<StripeSettings> {
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        let key = cfg.stripe_secret_key.clone()?;
        let ret = env("DOWZE_NOTE_BILLING_RETURN_URL").unwrap_or_else(|| format!("{}/billing", cfg.public_url.trim_end_matches('/')));
        Some(StripeSettings {
            secret_key: key,
            api_base: env("DOWZE_NOTE_STRIPE_API_BASE").unwrap_or_else(|| "https://api.stripe.com".into()),
            prices: cfg.stripe_prices.clone(),
            success_url: format!("{ret}/success?session_id={{CHECKOUT_SESSION_ID}}"),
            cancel_url: format!("{ret}/cancel"),
            portal_return_url: ret,
        })
    }

    /// Plan et période d'un prix.
    pub fn plan_for_price(&self, price: &str) -> Option<(String, String)> {
        self.prices.iter().find(|(_, p)| p.as_str() == price).and_then(|(k, _)| k.split_once(':').map(|(a, b)| (a.to_string(), b.to_string())))
    }
}

fn cfg(st: &AppState) -> ApiResult<&StripeSettings> {
    st.rights.settings.stripe.as_ref().ok_or_else(|| ApiError::unavailable("paiement web non configuré"))
}

/// Appel de l'API Stripe (formulaire).
async fn api(st: &AppState, method: reqwest::Method, path: &str, form: &[(String, String)], idempotency: Option<String>) -> ApiResult<Value> {
    let c = cfg(st)?;
    let mut r = st.http.request(method, format!("{}{path}", c.api_base.trim_end_matches('/'))).basic_auth(&c.secret_key, Some(""));
    if !form.is_empty() {
        let body = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(form.iter()).finish();
        r = r.header("content-type", "application/x-www-form-urlencoded").body(body);
    }
    if let Some(k) = idempotency {
        r = r.header("idempotency-key", k);
    }
    let resp = r.send().await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    let status = resp.status();
    let v: Value = resp.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        tracing::warn!(status = %status, error = %v["error"]["message"], "Stripe a refusé la requête");
        return Err(ApiError::unavailable(format!("Stripe : {status}")));
    }
    Ok(v)
}

fn f(k: &str, v: impl ToString) -> (String, String) {
    (k.to_string(), v.to_string())
}

fn subject_meta(s: Subject) -> (&'static str, String) {
    match s {
        Subject::User(u) => ("user_id", u.to_string()),
        Subject::Org(o) => ("org_id", o.to_string()),
    }
}

/// Client Stripe du titulaire (créé à la demande, réutilisé ensuite).
pub async fn customer_for(st: &AppState, s: Subject, email: &str) -> ApiResult<String> {
    let (kind, id) = match s {
        Subject::User(u) => ("user", u),
        Subject::Org(o) => ("org", o),
    };
    if let Some(c) = sqlx::query_scalar::<_, String>("select customer_id from billing_customers where subject_kind = $1 and subject_id = $2 and provider = 'stripe'").bind(kind).bind(id).fetch_optional(&st.db).await? {
        return Ok(c);
    }
    let (mk, mv) = subject_meta(s);
    let v = api(st, reqwest::Method::POST, "/v1/customers", &[f("email", email), f(&format!("metadata[{mk}]"), &mv)], Some(format!("customer-{kind}-{id}"))).await?;
    let c = v["id"].as_str().ok_or_else(|| ApiError::unavailable("client Stripe sans identifiant"))?.to_string();
    remember_customer(st, s, &c).await?;
    Ok(c)
}

async fn remember_customer(st: &AppState, s: Subject, customer: &str) -> ApiResult<()> {
    let (kind, id) = match s {
        Subject::User(u) => ("user", u),
        Subject::Org(o) => ("org", o),
    };
    sqlx::query("insert into billing_customers (subject_kind, subject_id, provider, customer_id) values ($1,$2,'stripe',$3) on conflict do nothing").bind(kind).bind(id).bind(customer).execute(&st.db).await?;
    Ok(())
}

/// Session Checkout (abonnement, ou achat unique pour une période `once`).
pub async fn checkout(st: &AppState, s: Subject, email: &str, plan: &str, period: &str, seats: Option<i32>) -> ApiResult<String> {
    let c = cfg(st)?;
    let price = c.prices.get(&format!("{plan}:{period}")).ok_or_else(|| ApiError::invalid(format!("prix non configuré pour {plan}:{period}")))?.clone();
    let customer = customer_for(st, s, email).await?;
    let (mk, mv) = subject_meta(s);
    let once = period == "once";
    let mut form = vec![
        f("mode", if once { "payment" } else { "subscription" }),
        f("customer", &customer),
        f("line_items[0][price]", &price),
        f("line_items[0][quantity]", seats.unwrap_or(1).max(1)),
        f("client_reference_id", &mv),
        f(&format!("metadata[{mk}]"), &mv),
        f("metadata[plan]", plan),
        f("metadata[period]", period),
        f("success_url", &c.success_url),
        f("cancel_url", &c.cancel_url),
        f("allow_promotion_codes", "true"),
    ];
    if let Some(n) = seats {
        form.push(f("metadata[seats]", n));
    }
    if !once {
        form.push(f(&format!("subscription_data[metadata][{mk}]"), &mv));
        form.push(f("subscription_data[metadata][plan]", plan));
        form.push(f("subscription_data[metadata][period]", period));
    }
    let v = api(st, reqwest::Method::POST, "/v1/checkout/sessions", &form, None).await?;
    v["url"].as_str().map(str::to_string).ok_or_else(|| ApiError::unavailable("URL Checkout absente"))
}

/// Session du portail client (`action` : `change_plan`, `cancel`, `update_payment`).
pub async fn portal(st: &AppState, s: Subject, action: &str) -> ApiResult<String> {
    let c = cfg(st)?;
    let (kind, id) = match s {
        Subject::User(u) => ("user", u),
        Subject::Org(o) => ("org", o),
    };
    let customer: String = sqlx::query_scalar("select customer_id from billing_customers where subject_kind = $1 and subject_id = $2 and provider = 'stripe'")
        .bind(kind)
        .bind(id)
        .fetch_optional(&st.db)
        .await?
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "not_found", "aucun client Stripe"))?;
    let mut form = vec![f("customer", &customer), f("return_url", &c.portal_return_url)];
    let sub = live_stripe_grant(st, s).await?.map(|g| g.external_id);
    match (action, sub) {
        ("cancel", Some(sub)) => {
            form.push(f("flow_data[type]", "subscription_cancel"));
            form.push(f("flow_data[subscription_cancel][subscription]", sub));
        }
        ("change_plan", Some(sub)) => {
            form.push(f("flow_data[type]", "subscription_update"));
            form.push(f("flow_data[subscription_update][subscription]", sub));
        }
        ("update_payment", _) => form.push(f("flow_data[type]", "payment_method_update")),
        _ => {}
    }
    let v = api(st, reqwest::Method::POST, "/v1/billing_portal/sessions", &form, None).await?;
    v["url"].as_str().map(str::to_string).ok_or_else(|| ApiError::unavailable("URL du portail absente"))
}

/// Octroi Stripe vivant du titulaire.
pub async fn live_stripe_grant(st: &AppState, s: Subject) -> ApiResult<Option<super::Grant>> {
    let now = st.clock.now_ms();
    Ok(super::grants_of(st, s).await?.into_iter().filter(|g| g.source == "stripe" && g.is_live(now) && g.period.as_deref() != Some("once")).max_by_key(|g| g.updated_at_ms))
}

fn status_to_state(status: &str, cancel_at_period_end: bool) -> &'static str {
    match status {
        "active" if cancel_at_period_end => "cancelled",
        "active" => "active",
        "trialing" => "trialing",
        "past_due" => "grace",
        "unpaid" => "on_hold",
        "incomplete" => "pending",
        "paused" => "paused",
        _ => "expired",
    }
}

fn period_end(o: &Value) -> Option<i64> {
    o["current_period_end"].as_i64().or_else(|| o["items"]["data"][0]["current_period_end"].as_i64()).map(|s| s * 1000)
}

/// Applique un objet `subscription` Stripe (webhook ou réponse de l'API).
pub async fn apply_subscription(st: &AppState, provider: &str, o: &Value, deleted: bool, event_at_ms: i64) -> ApiResult<()> {
    let ext = o["id"].as_str().unwrap_or("");
    if ext.is_empty() {
        return Ok(());
    }
    let existing = find(st, provider, ext).await?;
    let meta = &o["metadata"];
    let subject = if let Some(org) = meta["org_id"].as_str().and_then(|s| s.parse::<Uuid>().ok()) {
        Some(Subject::Org(org))
    } else if let Some(u) = meta["user_id"].as_str().and_then(|s| s.parse::<Uuid>().ok()) {
        Some(Subject::User(u))
    } else if let Some(g) = &existing {
        Some(if g.subject_kind == "org" { Subject::Org(g.subject_id) } else { Subject::User(g.subject_id) })
    } else if let Some(c) = o["customer"].as_str() {
        sqlx::query_as::<_, (String, Uuid)>("select subject_kind, subject_id from billing_customers where provider = 'stripe' and customer_id = $1")
            .bind(c)
            .fetch_optional(&st.db)
            .await?
            .map(|(k, id)| if k == "org" { Subject::Org(id) } else { Subject::User(id) })
    } else {
        None
    };
    let Some(subject) = subject else { return Ok(()) };
    let price = o["items"]["data"][0]["price"]["id"].as_str();
    let by_price = price.and_then(|p| st.rights.settings.stripe.as_ref().and_then(|c| c.plan_for_price(p)));
    let plan = meta["plan"].as_str().map(str::to_string).or(by_price.as_ref().map(|x| x.0.clone())).or(existing.as_ref().map(|g| g.plan.clone()));
    let Some(plan) = plan else { return Ok(()) };
    let period = meta["period"]
        .as_str()
        .map(str::to_string)
        .or(by_price.map(|x| x.1))
        .or_else(|| o["items"]["data"][0]["price"]["recurring"]["interval"].as_str().map(|i| if i == "year" { "yearly".into() } else { "monthly".into() }));
    let cape = o["cancel_at_period_end"].as_bool().unwrap_or(false);
    let state = if deleted { "expired" } else { status_to_state(o["status"].as_str().unwrap_or("active"), cape) };
    let now = st.clock.now_ms();
    let end = period_end(o);
    let mut g = GrantInput::new(subject, &plan, provider, ext, state, &format!("stripe:{}", o["status"].as_str().unwrap_or("deleted")));
    g.period = period;
    g.seats = o["items"]["data"][0]["quantity"].as_i64().or(o["quantity"].as_i64()).map(|q| q as i32).filter(|_| matches!(subject, Subject::Org(_)));
    g.auto_renew = !cape && !deleted;
    g.expires_at_ms = if deleted { o["ended_at"].as_i64().map(|s| s * 1000).or(Some(now)) } else { end };
    g.renews_at_ms = end.filter(|_| g.auto_renew);
    g.cancel_at_ms = o["cancel_at"].as_i64().map(|s| s * 1000).or(end.filter(|_| cape));
    g.trial_ends_at_ms = o["trial_end"].as_i64().map(|s| s * 1000).filter(|_| state == "trialing");
    if state == "grace" {
        // Délai de grâce ouvert au premier échec, jamais prolongé par les événements suivants.
        let prev = existing.as_ref().and_then(|e| e.grace_until_ms);
        g.grace_until_ms = Some(prev.unwrap_or(now + st.rights.settings.grace_days * 86_400_000));
    }
    g.event_at_ms = if deleted { 0 } else { event_at_ms };
    upsert(st, g).await?;
    Ok(())
}

fn invoice_subscription(o: &Value) -> Option<String> {
    o["subscription"].as_str().or_else(|| o["parent"]["subscription_details"]["subscription"].as_str()).map(str::to_string)
}

/// Traite un événement Stripe vérifié. `provider` : `stripe` (ou `fake` en démonstration).
pub async fn handle_event(st: &AppState, provider: &str, ev: &Value) -> ApiResult<()> {
    let o = &ev["data"]["object"];
    let at = ev["created"].as_i64().map(|s| s * 1000).unwrap_or(0);
    let now = st.clock.now_ms();
    match ev["type"].as_str().unwrap_or("") {
        "checkout.session.completed" => {
            let meta = &o["metadata"];
            let subject = if let Some(org) = meta["org_id"].as_str().and_then(|s| s.parse().ok()) {
                Subject::Org(org)
            } else if let Some(u) = o["client_reference_id"].as_str().or(meta["user_id"].as_str()).and_then(|s| s.parse().ok()) {
                Subject::User(u)
            } else {
                return Ok(());
            };
            if let Some(c) = o["customer"].as_str() {
                remember_customer(st, subject, c).await?;
            }
            let Some(plan) = meta["plan"].as_str() else { return Ok(()) };
            let once = o["mode"].as_str() == Some("payment");
            let ext = if once { o["payment_intent"].as_str().or(o["id"].as_str()) } else { o["subscription"].as_str() }.unwrap_or("");
            if ext.is_empty() {
                return Ok(());
            }
            if !once && find(st, provider, ext).await?.is_some() {
                // L'abonnement est déjà connu (événement `customer.subscription.*` arrivé avant).
                return Ok(());
            }
            let mut g = GrantInput::new(subject, plan, provider, ext, "active", "stripe:checkout");
            g.period = meta["period"].as_str().map(str::to_string);
            g.seats = meta["seats"].as_str().and_then(|s| s.parse().ok()).or(meta["seats"].as_i64().map(|x| x as i32));
            if once {
                g.auto_renew = false;
                g.period = Some("once".into());
            }
            g.event_at_ms = at;
            upsert(st, g).await?;
        }
        "customer.subscription.created" | "customer.subscription.updated" => apply_subscription(st, provider, o, false, at).await?,
        "customer.subscription.deleted" => apply_subscription(st, provider, o, true, at).await?,
        "invoice.payment_failed" => {
            if let Some(sub) = invoice_subscription(o) {
                if let Some(g) = find(st, provider, &sub).await? {
                    if matches!(g.state.as_str(), "active" | "trialing" | "grace") {
                        let until = g.grace_until_ms.unwrap_or(now + st.rights.settings.grace_days * 86_400_000);
                        transition(st, provider, &sub, "grace", "stripe:payment_failed", at, |x| x.grace_until_ms = Some(until)).await?;
                    }
                }
            }
        }
        "invoice.paid" | "invoice.payment_succeeded" => {
            if let Some(sub) = invoice_subscription(o) {
                if let Some(g) = find(st, provider, &sub).await? {
                    let end = o["lines"]["data"][0]["period"]["end"].as_i64().map(|s| s * 1000);
                    if matches!(g.state.as_str(), "grace" | "past_due" | "on_hold" | "pending" | "active" | "trialing") {
                        transition(st, provider, &sub, "active", "stripe:invoice_paid", at, |x| {
                            x.grace_until_ms = None;
                            if let Some(e) = end {
                                x.expires_at_ms = Some(e.max(x.expires_at_ms.unwrap_or(0)));
                                x.renews_at_ms = x.expires_at_ms;
                            }
                        })
                        .await?;
                    }
                }
            }
        }
        "charge.refunded" => {
            let full = o["refunded"].as_bool().unwrap_or(false) || o["amount_refunded"].as_i64().is_some_and(|r| r >= o["amount"].as_i64().unwrap_or(i64::MAX));
            if !full {
                return Ok(());
            }
            let pi = o["payment_intent"].as_str().unwrap_or("");
            // Achat unique : octroi indexé par le paiement ; abonnement : facture correspondante.
            let ext = if find(st, provider, pi).await?.is_some() {
                Some(pi.to_string())
            } else {
                match o["invoice"].as_str() {
                    Some(inv) => sqlx::query_scalar::<_, Option<String>>(
                        "select payload->'data'->'object'->>'subscription' from billing_events where provider = $1 and payload->'data'->'object'->>'id' = $2
                         and payload->>'type' in ('invoice.paid','invoice.payment_succeeded','invoice.payment_failed') limit 1",
                    )
                    .bind(provider)
                    .bind(inv)
                    .fetch_optional(&st.db)
                    .await?
                    .flatten(),
                    None => sqlx::query_scalar::<_, Option<String>>(
                        "select payload->'data'->'object'->>'subscription' from billing_events where provider = $1 and payload->'data'->'object'->>'payment_intent' = $2
                         and payload->>'type' in ('invoice.paid','invoice.payment_succeeded') limit 1",
                    )
                    .bind(provider)
                    .bind(pi)
                    .fetch_optional(&st.db)
                    .await?
                    .flatten(),
                }
            };
            if let Some(ext) = ext {
                transition(st, provider, &ext, "refunded", "stripe:refunded", 0, |x| {
                    x.auto_renew = false;
                    x.expires_at_ms = Some(now);
                })
                .await?;
            }
        }
        _ => {}
    }
    Ok(())
}

// ------------------------------------------------------------------------------- routes

/// Corps de `POST /v1/billing/change`.
#[derive(Deserialize)]
pub struct ChangeBody {
    /// Nouveau plan.
    pub plan: String,
    /// Période.
    pub period: String,
}

async fn subscription_item(st: &AppState, sub: &str) -> ApiResult<String> {
    let v = api(st, reqwest::Method::GET, &format!("/v1/subscriptions/{sub}"), &[], None).await?;
    v["items"]["data"][0]["id"].as_str().map(str::to_string).ok_or_else(|| ApiError::unavailable("abonnement Stripe sans ligne"))
}

/// `POST /v1/billing/change {plan, period}` : changement d'offre au prorata (montée facturée
/// tout de suite, descente créditée sur la prochaine facture).
pub async fn change_plan(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ChangeBody>) -> ApiResult<Json<Value>> {
    let c = cfg(&st)?;
    let g = live_stripe_grant(&st, Subject::User(user.user_id)).await?.ok_or_else(|| ApiError::new(StatusCode::CONFLICT, "no_web_subscription", "aucun abonnement web à modifier"))?;
    let price = c.prices.get(&format!("{}:{}", b.plan, b.period)).ok_or_else(|| ApiError::invalid("prix non configuré"))?.clone();
    let upgrade = st.plans.get(&b.plan).map(|p| p.sort).unwrap_or(0) > st.plans.get(&g.plan).map(|p| p.sort).unwrap_or(0);
    let item = subscription_item(&st, &g.external_id).await?;
    let form = [
        f("items[0][id]", &item),
        f("items[0][price]", &price),
        f("proration_behavior", if upgrade { "always_invoice" } else { "create_prorations" }),
        f("metadata[plan]", &b.plan),
        f("metadata[period]", &b.period),
        f("metadata[user_id]", user.user_id),
    ];
    let v = api(&st, reqwest::Method::POST, &format!("/v1/subscriptions/{}", g.external_id), &form, None).await?;
    apply_subscription(&st, "stripe", &v, false, 0).await?;
    Ok(Json(crate::entitlements::to_json(&st, user.user_id).await?))
}

async fn set_cancel(st: &AppState, user: Uuid, cancel: bool) -> ApiResult<Json<Value>> {
    let g = live_stripe_grant(st, Subject::User(user)).await?.ok_or_else(|| ApiError::new(StatusCode::CONFLICT, "no_web_subscription", "aucun abonnement web"))?;
    let v = api(st, reqwest::Method::POST, &format!("/v1/subscriptions/{}", g.external_id), &[f("cancel_at_period_end", cancel)], None).await?;
    apply_subscription(st, "stripe", &v, false, 0).await?;
    Ok(Json(crate::entitlements::to_json(st, user).await?))
}

/// `POST /v1/billing/cancel` : résiliation à l'échéance (accès conservé jusque-là).
pub async fn cancel(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    set_cancel(&st, user.user_id, true).await
}

/// `POST /v1/billing/resume` : annule une résiliation programmée.
pub async fn resume(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    set_cancel(&st, user.user_id, false).await
}

/// Nombre de sièges d'un abonnement d'organisation (au prorata).
pub async fn set_quantity(st: &AppState, org: Uuid, seats: i32) -> ApiResult<()> {
    let g = live_stripe_grant(st, Subject::Org(org)).await?.ok_or_else(|| ApiError::new(StatusCode::CONFLICT, "no_web_subscription", "aucun abonnement d'organisation"))?;
    let item = subscription_item(st, &g.external_id).await?;
    let form = [f("items[0][id]", &item), f("items[0][quantity]", seats), f("proration_behavior", "create_prorations"), f("metadata[org_id]", org)];
    let v = api(st, reqwest::Method::POST, &format!("/v1/subscriptions/{}", g.external_id), &form, None).await?;
    apply_subscription(st, "stripe", &v, false, 0).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn states() {
        assert_eq!(status_to_state("active", true), "cancelled");
        assert_eq!(status_to_state("past_due", false), "grace");
        assert_eq!(status_to_state("unpaid", false), "on_hold");
        assert_eq!(status_to_state("canceled", false), "expired");
        assert_eq!(period_end(&json!({ "items": { "data": [{ "current_period_end": 10 }] } })), Some(10_000));
    }
}

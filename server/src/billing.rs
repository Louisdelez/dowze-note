//! Facturation (§17), facultative : catalogue, paiement web (Stripe), reçus des magasins
//! (App Store, Google Play), webhooks signés, essais, codes cadeaux / promotionnels /
//! parrainage. Fournisseurs derrière [`PaymentProvider`] et [`StoreVerifier`], avec des
//! implémentations factices pour les tests et les instances de démonstration.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::Sha256;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::{random_code, JsonBody};
use crate::AppState;

/// Changement d'abonnement décidé par un prestataire.
#[derive(Clone, Debug)]
pub struct SubscriptionUpdate {
    /// Utilisateur (si connu par le prestataire).
    pub user_id: Option<Uuid>,
    /// Identifiant externe (abonnement chez le prestataire).
    pub external_id: String,
    /// Plan.
    pub plan: Option<String>,
    /// État (`active`, `trialing`, `past_due`, `cancelled`, `expired`).
    pub state: String,
    /// Période.
    pub period: Option<String>,
    /// Renouvellement.
    pub renews_at_ms: Option<i64>,
    /// Résiliation programmée.
    pub cancel_at_ms: Option<i64>,
    /// Expiration.
    pub expires_at_ms: Option<i64>,
    /// Source.
    pub source: String,
}

/// Événement de webhook.
pub struct WebhookEvent {
    /// Identifiant (idempotence).
    pub id: String,
    /// Changement éventuel.
    pub update: Option<SubscriptionUpdate>,
    /// Contenu brut.
    pub raw: Value,
}

/// Prestataire de paiement web.
#[async_trait]
pub trait PaymentProvider: Send + Sync + 'static {
    /// Nom (`stripe`, `fake`).
    fn name(&self) -> &'static str;
    /// URL de paiement.
    async fn checkout(&self, user: Uuid, email: &str, plan: &str, period: &str) -> anyhow::Result<String>;
    /// URL du portail client.
    async fn portal(&self, external_id: Option<&str>, action: &str) -> anyhow::Result<String>;
    /// Vérifie et lit un webhook.
    fn webhook(&self, headers: &HeaderMap, body: &[u8], now_s: i64) -> anyhow::Result<WebhookEvent>;
}

/// Achat vérifié auprès d'un magasin.
#[derive(Clone, Debug)]
pub struct VerifiedPurchase {
    /// Plan.
    pub plan: String,
    /// Période.
    pub period: String,
    /// Expiration.
    pub expires_at_ms: Option<i64>,
    /// Identifiant de transaction d'origine.
    pub external_id: String,
    /// Essai.
    pub trial: bool,
}

/// Vérification de reçus d'un magasin.
#[async_trait]
pub trait StoreVerifier: Send + Sync + 'static {
    /// Vérifie un reçu.
    async fn verify(&self, receipt: &str, now_ms: i64) -> anyhow::Result<VerifiedPurchase>;
}

// ---------------------------------------------------------------- Stripe

/// Vérifie l'en-tête `Stripe-Signature` (`t=…,v1=…`, HMAC-SHA256 de `t.corps`, tolérance 5 min).
pub fn verify_stripe_signature(secret: &str, header: &str, body: &[u8], now_s: i64) -> bool {
    let mut t = None;
    let mut sigs = Vec::new();
    for part in header.split(',') {
        match part.split_once('=') {
            Some(("t", v)) => t = v.parse::<i64>().ok(),
            Some(("v1", v)) => sigs.push(v.to_string()),
            _ => {}
        }
    }
    let Some(t) = t else { return false };
    if (now_s - t).abs() > 300 {
        return false;
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("clé HMAC");
    mac.update(format!("{t}.").as_bytes());
    mac.update(body);
    let expected = hex::encode(mac.finalize().into_bytes());
    sigs.iter().any(|s| s.len() == expected.len() && s.bytes().zip(expected.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0)
}

/// Signe un corps comme Stripe (tests, outils).
pub fn stripe_signature(secret: &str, body: &[u8], t: i64) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("clé HMAC");
    mac.update(format!("{t}.").as_bytes());
    mac.update(body);
    format!("t={t},v1={}", hex::encode(mac.finalize().into_bytes()))
}

fn stripe_state(s: &str) -> &'static str {
    match s {
        "active" => "active",
        "trialing" => "trialing",
        "past_due" | "unpaid" | "incomplete" => "past_due",
        "canceled" => "cancelled",
        _ => "expired",
    }
}

/// Lit un événement Stripe (format commun au prestataire réel et au factice).
fn parse_stripe_event(v: Value) -> anyhow::Result<WebhookEvent> {
    let id = v["id"].as_str().ok_or_else(|| anyhow::anyhow!("id manquant"))?.to_string();
    let o = &v["data"]["object"];
    let update = match v["type"].as_str() {
        Some("checkout.session.completed") => Some(SubscriptionUpdate {
            user_id: o["client_reference_id"].as_str().and_then(|s| s.parse().ok()),
            external_id: o["subscription"].as_str().unwrap_or("").to_string(),
            plan: o["metadata"]["plan"].as_str().map(String::from),
            state: "active".into(),
            period: o["metadata"]["period"].as_str().map(String::from),
            renews_at_ms: None,
            cancel_at_ms: None,
            expires_at_ms: None,
            source: "stripe".into(),
        }),
        Some("customer.subscription.updated" | "customer.subscription.created" | "customer.subscription.deleted") => Some(SubscriptionUpdate {
            user_id: o["metadata"]["user_id"].as_str().and_then(|s| s.parse().ok()),
            external_id: o["id"].as_str().unwrap_or("").to_string(),
            plan: o["metadata"]["plan"].as_str().map(String::from),
            state: if v["type"] == "customer.subscription.deleted" { "expired".into() } else { stripe_state(o["status"].as_str().unwrap_or("")).into() },
            period: o["metadata"]["period"].as_str().map(String::from),
            renews_at_ms: o["current_period_end"].as_i64().map(|s| s * 1000),
            cancel_at_ms: o["cancel_at"].as_i64().map(|s| s * 1000),
            expires_at_ms: o["ended_at"].as_i64().map(|s| s * 1000),
            source: "stripe".into(),
        }),
        _ => None,
    };
    Ok(WebhookEvent { id, update, raw: v })
}

/// Stripe (API REST ; non testé contre le service réel).
pub struct StripeProvider {
    http: reqwest::Client,
    key: String,
    webhook_secret: String,
    prices: std::collections::BTreeMap<String, String>,
    public_url: String,
}

impl StripeProvider {
    /// Nouveau prestataire.
    pub fn new(http: reqwest::Client, key: String, webhook_secret: String, prices: std::collections::BTreeMap<String, String>, public_url: String) -> Self {
        StripeProvider { http, key, webhook_secret, prices, public_url }
    }
}

#[async_trait]
impl PaymentProvider for StripeProvider {
    fn name(&self) -> &'static str {
        "stripe"
    }
    async fn checkout(&self, user: Uuid, email: &str, plan: &str, period: &str) -> anyhow::Result<String> {
        let price = self.prices.get(&format!("{plan}:{period}")).ok_or_else(|| anyhow::anyhow!("prix non configuré pour {plan}:{period}"))?;
        let form = [
            ("mode", "subscription".to_string()),
            ("line_items[0][price]", price.clone()),
            ("line_items[0][quantity]", "1".into()),
            ("client_reference_id", user.to_string()),
            ("customer_email", email.to_string()),
            ("metadata[plan]", plan.into()),
            ("metadata[period]", period.into()),
            ("subscription_data[metadata][user_id]", user.to_string()),
            ("subscription_data[metadata][plan]", plan.into()),
            ("subscription_data[metadata][period]", period.into()),
            ("success_url", format!("{}/billing/success", self.public_url)),
            ("cancel_url", format!("{}/billing/cancel", self.public_url)),
        ];
        let body = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(form.iter()).finish();
        let v: Value = self
            .http
            .post("https://api.stripe.com/v1/checkout/sessions")
            .basic_auth(&self.key, Some(""))
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        v["url"].as_str().map(String::from).ok_or_else(|| anyhow::anyhow!("url absente"))
    }
    async fn portal(&self, external_id: Option<&str>, _action: &str) -> anyhow::Result<String> {
        let customer = external_id.and_then(|e| e.split('|').next()).ok_or_else(|| anyhow::anyhow!("client Stripe inconnu"))?;
        let body = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("customer", customer)
            .append_pair("return_url", &format!("{}/billing", self.public_url))
            .finish();
        let v: Value = self
            .http
            .post("https://api.stripe.com/v1/billing_portal/sessions")
            .basic_auth(&self.key, Some(""))
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        v["url"].as_str().map(String::from).ok_or_else(|| anyhow::anyhow!("url absente"))
    }
    fn webhook(&self, headers: &HeaderMap, body: &[u8], now_s: i64) -> anyhow::Result<WebhookEvent> {
        let sig = headers.get("stripe-signature").and_then(|v| v.to_str().ok()).unwrap_or("");
        anyhow::ensure!(verify_stripe_signature(&self.webhook_secret, sig, body, now_s), "signature invalide");
        parse_stripe_event(serde_json::from_slice(body)?)
    }
}

/// Prestataire factice : URL locale, webhooks au format Stripe signés avec le secret configuré.
pub struct FakePayment {
    /// Secret de signature des webhooks.
    pub webhook_secret: String,
    /// URL publique.
    pub public_url: String,
}

#[async_trait]
impl PaymentProvider for FakePayment {
    fn name(&self) -> &'static str {
        "fake"
    }
    async fn checkout(&self, user: Uuid, _email: &str, plan: &str, period: &str) -> anyhow::Result<String> {
        Ok(format!("{}/billing/fake-checkout?user={user}&plan={plan}&period={period}", self.public_url))
    }
    async fn portal(&self, _external_id: Option<&str>, action: &str) -> anyhow::Result<String> {
        Ok(format!("{}/billing/fake-portal?action={action}", self.public_url))
    }
    fn webhook(&self, headers: &HeaderMap, body: &[u8], now_s: i64) -> anyhow::Result<WebhookEvent> {
        let sig = headers.get("stripe-signature").and_then(|v| v.to_str().ok()).unwrap_or("");
        anyhow::ensure!(verify_stripe_signature(&self.webhook_secret, sig, body, now_s), "signature invalide");
        let mut e = parse_stripe_event(serde_json::from_slice(body)?)?;
        if let Some(u) = &mut e.update {
            u.source = "fake".into();
        }
        Ok(e)
    }
}

/// Magasin factice : reçu `fake:<plan>:<période>:<jours>`.
pub struct FakeStore;

#[async_trait]
impl StoreVerifier for FakeStore {
    async fn verify(&self, receipt: &str, now_ms: i64) -> anyhow::Result<VerifiedPurchase> {
        let p: Vec<&str> = receipt.split(':').collect();
        anyhow::ensure!(p.len() == 4 && p[0] == "fake", "reçu invalide");
        let days: i64 = p[3].parse()?;
        Ok(VerifiedPurchase {
            plan: p[1].into(),
            period: p[2].into(),
            expires_at_ms: Some(now_ms + days * 86_400_000),
            external_id: format!("fake-{}", crate::storage::sha512_hex(receipt.as_bytes()).get(..16).unwrap_or("")),
            trial: false,
        })
    }
}

/// Magasin non configuré (Apple / Google sans identifiants) : refus explicite.
pub struct UnconfiguredStore(pub &'static str);

#[async_trait]
impl StoreVerifier for UnconfiguredStore {
    async fn verify(&self, _receipt: &str, _now_ms: i64) -> anyhow::Result<VerifiedPurchase> {
        anyhow::bail!("vérification {} non configurée sur cette instance", self.0)
    }
}

/// Prestataires de facturation.
#[derive(Clone, Default)]
pub struct Billing {
    /// Paiement web.
    pub payment: Option<Arc<dyn PaymentProvider>>,
    /// Magasins.
    pub stores: HashMap<String, Arc<dyn StoreVerifier>>,
}

// ---------------------------------------------------------------- routes

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/billing/plans", get(plans))
        .route("/v1/billing/checkout", post(checkout))
        .route("/v1/billing/portal", post(portal))
        .route("/v1/billing/receipts/{store}", post(receipt))
        .route("/v1/billing/webhooks/{provider}", post(webhook))
        .route("/v1/billing/subscription", get(subscription))
        .route("/v1/billing/trial", post(start_trial).delete(cancel_trial))
        .route("/v1/billing/codes/redeem", post(redeem))
        .route("/v1/billing/referral", get(referral))
}

async fn plans(State(st): State<AppState>) -> Json<Value> {
    Json(json!({ "items": st.plans.all().iter().filter(|p| p.plan != "unlimited").map(|p| json!({
        "plan": p.plan, "name": p.display_name, "periods": p.prices, "capabilities": p.capabilities, "limits": p.limits })).collect::<Vec<_>>() }))
}

#[derive(Deserialize)]
struct CheckoutBody {
    plan: String,
    period: String,
}

async fn checkout(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<CheckoutBody>) -> ApiResult<Json<Value>> {
    let plan = st.plans.get(&b.plan).filter(|p| p.paid || b.period == "once").ok_or_else(|| ApiError::invalid("plan inconnu"))?;
    let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    if st.rights.settings.stripe.is_some() {
        let url = crate::rights::stripe::checkout(&st, crate::rights::Subject::User(user.user_id), &email, &plan.plan, &b.period, None).await?;
        return Ok(Json(json!({ "checkout_url": url })));
    }
    let p = st.billing.payment.clone().ok_or_else(|| ApiError::unavailable("facturation désactivée"))?;
    let url = p.checkout(user.user_id, &email, &plan.plan, &b.period).await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    Ok(Json(json!({ "checkout_url": url })))
}

#[derive(Deserialize)]
struct PortalBody {
    action: Option<String>,
}

async fn portal(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<PortalBody>) -> ApiResult<Json<Value>> {
    if st.rights.settings.stripe.is_some() {
        let url = crate::rights::stripe::portal(&st, crate::rights::Subject::User(user.user_id), b.action.as_deref().unwrap_or("change_plan")).await?;
        return Ok(Json(json!({ "portal_url": url })));
    }
    let p = st.billing.payment.clone().ok_or_else(|| ApiError::unavailable("facturation désactivée"))?;
    let ext: Option<String> = sqlx::query_scalar("select external_id from subscriptions where user_id = $1").bind(user.user_id).fetch_optional(&st.db).await?.flatten();
    let url = p.portal(ext.as_deref(), b.action.as_deref().unwrap_or("change_plan")).await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    Ok(Json(json!({ "portal_url": url })))
}

/// Applique un changement d'abonnement : il devient un octroi du service de droits
/// ([`crate::rights`]), qui recalcule les droits et prévient l'utilisateur.
pub async fn apply_update(st: &AppState, u: &SubscriptionUpdate) -> ApiResult<Option<Uuid>> {
    let existing = crate::rights::find(st, &u.source, &u.external_id).await?;
    let user = match (u.user_id, &existing) {
        (Some(x), _) => Some(x),
        (None, Some(g)) if g.subject_kind == "user" => Some(g.subject_id),
        _ => None,
    };
    let Some(user) = user else { return Ok(None) };
    let Some(plan) = u.plan.clone().filter(|p| st.plans.get(p).is_some()).or(existing.as_ref().map(|g| g.plan.clone())) else { return Ok(None) };
    let state = match u.state.as_str() {
        "past_due" => "grace",
        "active" | "trialing" | "cancelled" | "expired" => u.state.as_str(),
        _ => "expired",
    };
    let mut g = crate::rights::GrantInput::new(crate::rights::Subject::User(user), &plan, &u.source, &u.external_id, state, "billing:update");
    g.period = u.period.clone();
    g.renews_at_ms = u.renews_at_ms;
    g.cancel_at_ms = u.cancel_at_ms;
    g.expires_at_ms = u.expires_at_ms.or(u.renews_at_ms);
    if state == "trialing" {
        g.trial_ends_at_ms = g.expires_at_ms;
    }
    if state == "grace" {
        g.grace_until_ms = Some(st.clock.now_ms() + st.rights.settings.grace_days * 86_400_000);
    }
    crate::rights::upsert(st, g).await?;
    Ok(Some(user))
}

#[derive(Deserialize)]
struct ReceiptBody {
    receipt: String,
}

async fn receipt(State(st): State<AppState>, user: AuthUser, Path(store): Path<String>, JsonBody(b): JsonBody<ReceiptBody>) -> ApiResult<Json<Value>> {
    let v = st.billing.stores.get(&store).cloned().ok_or_else(ApiError::not_found)?;
    let p = v.verify(&b.receipt, st.clock.now_ms()).await.map_err(|e| ApiError::unprocessable("invalid_request", e.to_string()))?;
    // Un même achat ne peut pas servir à plusieurs comptes.
    let other: Option<Uuid> = sqlx::query_scalar("select user_id from subscriptions where external_id = $1 and user_id <> $2").bind(&p.external_id).bind(user.user_id).fetch_optional(&st.db).await?;
    if other.is_some() {
        return Err(ApiError::conflict("conflict_retry", "achat déjà associé à un autre compte"));
    }
    let u = SubscriptionUpdate {
        user_id: Some(user.user_id),
        external_id: p.external_id,
        plan: Some(p.plan),
        state: if p.trial { "trialing".into() } else { "active".into() },
        period: Some(p.period),
        renews_at_ms: p.expires_at_ms,
        cancel_at_ms: None,
        expires_at_ms: p.expires_at_ms,
        source: store,
    };
    apply_update(&st, &u).await?;
    Ok(Json(crate::entitlements::to_json(&st, user.user_id).await?))
}

async fn webhook(State(st): State<AppState>, Path(provider): Path<String>, headers: HeaderMap, body: Bytes) -> ApiResult<StatusCode> {
    let p = st.billing.payment.clone().filter(|p| p.name() == provider).ok_or_else(ApiError::not_found)?;
    let ev = p.webhook(&headers, &body, st.clock.now_ms() / 1000).map_err(|e| ApiError::new(StatusCode::BAD_REQUEST, "invalid_request", e.to_string()))?;
    let fresh = sqlx::query("insert into billing_events (event_id, provider, payload, received_at_ms) values ($1,$2,$3,$4) on conflict do nothing")
        .bind(&ev.id)
        .bind(&provider)
        .bind(&ev.raw)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    if fresh.rows_affected() > 0 {
        // Format Stripe (prestataire réel ou factice) : machine à états complète.
        crate::rights::stripe::handle_event(&st, &provider, &ev.raw).await?;
    }
    Ok(StatusCode::OK)
}

async fn subscription(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    type Row = (String, String, String, Option<String>, Option<i64>, Option<i64>, Option<i64>);
    let r: Option<Row> = sqlx::query_as("select plan, source, state, period, renews_at_ms, cancel_at_ms, trial_ends_at_ms from subscriptions where user_id = $1")
        .bind(user.user_id)
        .fetch_optional(&st.db)
        .await?;
    Ok(Json(match r {
        Some(r) => json!({ "plan": r.0, "source": r.1, "state": r.2, "period": r.3, "renews_at_ms": r.4, "cancel_at_ms": r.5, "trial_ends_at_ms": r.6 }),
        None => json!({ "plan": st.cfg.default_plan, "source": "none", "state": "active", "period": null, "renews_at_ms": null, "cancel_at_ms": null, "trial_ends_at_ms": null }),
    }))
}

/// Plan et durée de l'essai.
const TRIAL_PLAN: &str = "study";
const TRIAL_DAYS: i64 = 14;

async fn start_trial(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let used: bool = sqlx::query_scalar("update users set trial_used = true where user_id = $1 returning (select trial_used from users where user_id = $1)")
        .bind(user.user_id)
        .fetch_one(&st.db)
        .await?;
    if used {
        return Err(ApiError::conflict("conflict_retry", "essai déjà utilisé"));
    }
    let now = st.clock.now_ms();
    let live = crate::rights::grants_of(&st, crate::rights::Subject::User(user.user_id)).await?.iter().any(|g| g.is_live(now) && st.plans.get(&g.plan).is_some_and(|p| p.paid));
    let manual: Option<String> = sqlx::query_scalar("select state from subscriptions where user_id = $1 and state in ('active','trialing') and grant_id is null and plan <> $2").bind(user.user_id).bind(&st.cfg.default_plan).fetch_optional(&st.db).await?;
    if live || manual.is_some() {
        return Err(ApiError::conflict("conflict_retry", "abonnement déjà actif"));
    }
    let ends = now + TRIAL_DAYS * 86_400_000;
    let mut g = crate::rights::GrantInput::new(crate::rights::Subject::User(user.user_id), TRIAL_PLAN, "trial", &format!("trial-{}", user.user_id), "trialing", "trial:start");
    g.trial_ends_at_ms = Some(ends);
    g.expires_at_ms = Some(ends);
    g.auto_renew = false;
    crate::rights::upsert(&st, g).await?;
    Ok(Json(json!({ "plan": TRIAL_PLAN, "trial_ends_at_ms": ends })))
}

async fn cancel_trial(State(st): State<AppState>, user: AuthUser) -> ApiResult<StatusCode> {
    crate::rights::transition(&st, "trial", &format!("trial-{}", user.user_id), "expired", "trial:cancel", 0, |g| g.expires_at_ms = Some(st.clock.now_ms())).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct RedeemBody {
    code: String,
}

async fn redeem(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<RedeemBody>) -> ApiResult<Json<Value>> {
    let code = b.code.trim().to_uppercase();
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    let row: Option<(String, Option<String>, i32, Option<Uuid>)> = sqlx::query_as(
        "update redeem_codes set redemptions = redemptions + 1 where code = $1 and redemptions < max_redemptions returning kind, plan, days, owner_user_id",
    )
    .bind(&code)
    .fetch_optional(&mut *tx)
    .await?;
    let (kind, plan, days, owner) = row.ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "not_found", "code inconnu ou épuisé"))?;
    if owner == Some(user.user_id) {
        return Err(ApiError::invalid("on ne peut pas utiliser son propre code"));
    }
    let r = sqlx::query("insert into code_redemptions (code, user_id, at_ms) values ($1,$2,$3) on conflict do nothing").bind(&code).bind(user.user_id).bind(now).execute(&mut *tx).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::conflict("conflict_retry", "code déjà utilisé"));
    }
    let plan = plan.unwrap_or_else(|| TRIAL_PLAN.into());
    let until = now + i64::from(days) * 86_400_000;
    let (state, source) = if kind == "referral" { ("trialing", "referral") } else { ("active", "code") };
    tx.commit().await?;
    let mut g = crate::rights::GrantInput::new(crate::rights::Subject::User(user.user_id), &plan, source, &format!("{code}:{}", user.user_id), state, &format!("code:{kind}"));
    g.expires_at_ms = Some(until);
    g.trial_ends_at_ms = (state == "trialing").then_some(until);
    g.auto_renew = false;
    crate::rights::upsert(&st, g).await?;
    Ok(Json(json!({ "plan": plan, "until_ms": until, "kind": kind })))
}

async fn referral(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let existing: Option<(String, i32, i32)> = sqlx::query_as("select code, redemptions, max_redemptions from redeem_codes where owner_user_id = $1 and kind = 'referral'")
        .bind(user.user_id)
        .fetch_optional(&st.db)
        .await?;
    let (code, n, max) = match existing {
        Some(r) => r,
        None => {
            let code = format!("ENC-{}", random_code(8));
            sqlx::query("insert into redeem_codes (code, kind, plan, days, max_redemptions, owner_user_id, created_at_ms) values ($1,'referral',$2,30,20,$3,$4)")
                .bind(&code)
                .bind(TRIAL_PLAN)
                .bind(user.user_id)
                .bind(st.clock.now_ms())
                .execute(&st.db)
                .await?;
            (code, 0, 20)
        }
    };
    Ok(Json(json!({ "code": code, "url": format!("{}/r/{code}", st.cfg.public_url), "redemptions": n, "max_redemptions": max })))
}

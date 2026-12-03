//! App Store (StoreKit 2) : transactions signées vérifiées localement (chaîne `x5c` jusqu'à une
//! racine Apple fournie par la configuration), App Store Server API (statut faisant foi),
//! App Store Server Notifications v2, lien avec le compte par `appAccountToken`.
//!
//! Configuration (environnement uniquement) :
//!
//! | Variable | Rôle |
//! |---|---|
//! | `DOWZE_NOTE_APPLE_BUNDLE_ID` | identifiant de l'app (obligatoire pour activer le module) |
//! | `DOWZE_NOTE_APPLE_ROOT_CERTS` | racine(s) Apple en PEM, ou chemin d'un fichier PEM (« Apple Root CA - G3 ») |
//! | `DOWZE_NOTE_APPLE_ENVIRONMENTS` | environnements acceptés, défaut `Production` (ajouter `Sandbox` pour TestFlight) |
//! | `DOWZE_NOTE_APPLE_PRODUCTS` | `produit=plan:période,…` (période `once` : achat unique) |
//! | `DOWZE_NOTE_APPLE_IAP_KEY_ID`, `_ISSUER_ID`, `_PRIVATE_KEY` | clé d'achat intégré (App Store Server API) ; sans elle, seul le JWS du client fait foi |
//! | `DOWZE_NOTE_APPLE_API_BASE`, `DOWZE_NOTE_APPLE_SANDBOX_API_BASE` | points d'accès (essais) |

use std::collections::BTreeMap;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::x509::{verify_jws, Trust};
use super::{first_seen, product_map, upsert, GrantInput, Subject, Upsert};
use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::JsonBody;
use crate::AppState;

/// Clé de l'App Store Server API.
#[derive(Clone, Debug)]
pub struct AppleApiKey {
    /// `kid`.
    pub key_id: String,
    /// `iss`.
    pub issuer_id: String,
    /// Clé privée ES256 (PEM PKCS#8, fichier `.p8`).
    pub private_key_pem: String,
}

/// Réglages App Store.
#[derive(Clone, Debug)]
pub struct AppleSettings {
    /// Identifiant de l'app.
    pub bundle_id: String,
    /// Environnements acceptés.
    pub environments: Vec<String>,
    /// Racines et exigences.
    pub trust: Trust,
    /// Produits.
    pub products: BTreeMap<String, (String, String)>,
    /// Clé d'API.
    pub api_key: Option<AppleApiKey>,
    /// Base de production.
    pub api_base: String,
    /// Base du bac à sable.
    pub sandbox_api_base: String,
}

impl AppleSettings {
    /// Depuis l'environnement ; `None` sans `DOWZE_NOTE_APPLE_BUNDLE_ID`.
    pub fn from_env() -> Option<AppleSettings> {
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        let bundle_id = env("DOWZE_NOTE_APPLE_BUNDLE_ID")?;
        let roots_raw = env("DOWZE_NOTE_APPLE_ROOT_CERTS").unwrap_or_default();
        let pem = if roots_raw.contains("BEGIN CERTIFICATE") { roots_raw } else { std::fs::read_to_string(&roots_raw).unwrap_or_default() };
        let roots = super::x509::pem_to_der(&pem);
        if roots.is_empty() {
            tracing::warn!("DOWZE_NOTE_APPLE_ROOT_CERTS absent ou illisible : aucune transaction Apple ne sera acceptée");
        }
        Some(AppleSettings {
            bundle_id,
            environments: env("DOWZE_NOTE_APPLE_ENVIRONMENTS").unwrap_or_else(|| "Production".into()).split(',').map(|s| s.trim().to_string()).collect(),
            trust: Trust { roots, require_apple_oids: true },
            products: product_map(&env("DOWZE_NOTE_APPLE_PRODUCTS").unwrap_or_default()),
            api_key: match (env("DOWZE_NOTE_APPLE_IAP_KEY_ID"), env("DOWZE_NOTE_APPLE_IAP_ISSUER_ID"), env("DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY")) {
                (Some(key_id), Some(issuer_id), Some(key)) => Some(AppleApiKey { key_id, issuer_id, private_key_pem: read_pem(&key) }),
                _ => None,
            },
            api_base: env("DOWZE_NOTE_APPLE_API_BASE").unwrap_or_else(|| "https://api.storekit.itunes.apple.com".into()),
            sandbox_api_base: env("DOWZE_NOTE_APPLE_SANDBOX_API_BASE").unwrap_or_else(|| "https://api.storekit-sandbox.itunes.apple.com".into()),
        })
    }
}

/// Clé `.p8` : contenu PEM (les `\n` littéraux d'une variable sur une ligne sont acceptés) ou
/// chemin du fichier.
fn read_pem(v: &str) -> String {
    let v = v.trim();
    if v.starts_with("-----BEGIN") {
        v.replace("\\n", "\n")
    } else {
        std::fs::read_to_string(v).unwrap_or_else(|e| {
            tracing::warn!(error = %e, "DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY : fichier illisible");
            String::new()
        })
    }
}

fn cfg(st: &AppState) -> ApiResult<&AppleSettings> {
    st.rights.settings.apple.as_ref().ok_or_else(|| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "store_unconfigured", "App Store non configuré sur cette instance"))
}

fn invalid(e: impl Into<String>) -> ApiError {
    ApiError::unprocessable("invalid_receipt", e)
}

/// Vérifie un JWS Apple et le contrôle d'identité (app, environnement).
pub fn verify(c: &AppleSettings, jws: &str, now_ms: i64) -> ApiResult<Value> {
    verify_jws(jws, &c.trust, now_ms).map_err(invalid)
}

fn check_app(c: &AppleSettings, tx: &Value) -> ApiResult<()> {
    if tx["bundleId"].as_str() != Some(c.bundle_id.as_str()) {
        return Err(invalid("bundleId inattendu"));
    }
    let env = tx["environment"].as_str().unwrap_or("Production");
    if !c.environments.iter().any(|e| e == env) {
        return Err(invalid(format!("environnement {env} refusé")));
    }
    Ok(())
}

/// Octroi déduit d'une transaction (et de l'information de renouvellement).
pub fn transaction_to_grant(c: &AppleSettings, subject: Subject, tx: &Value, renewal: Option<&Value>, now: i64, reason: &str) -> ApiResult<GrantInput> {
    check_app(c, tx)?;
    let product = tx["productId"].as_str().unwrap_or("");
    let (plan, period) = c.products.get(product).cloned().ok_or_else(|| ApiError::unprocessable("unknown_product", format!("produit inconnu : {product}")))?;
    let original = tx["originalTransactionId"].as_str().or(tx["transactionId"].as_str()).ok_or_else(|| invalid("originalTransactionId absent"))?;
    let mut g = GrantInput::new(subject, &plan, "apple", original, "active", reason);
    g.product_id = Some(product.into());
    g.period = Some(period.clone());
    g.environment = tx["environment"].as_str().map(str::to_string);
    g.starts_at_ms = tx["originalPurchaseDate"].as_i64().or(tx["purchaseDate"].as_i64());
    g.event_at_ms = tx["signedDate"].as_i64().unwrap_or(0).max(renewal.and_then(|r| r["signedDate"].as_i64()).unwrap_or(0));
    let kind = tx["type"].as_str().unwrap_or("Auto-Renewable Subscription");
    let expires = tx["expiresDate"].as_i64();
    if tx["revocationDate"].as_i64().is_some() {
        g.state = if tx["revocationReason"].as_i64() == Some(1) || tx["revocationReason"].as_i64() == Some(0) { "refunded".into() } else { "revoked".into() };
        g.expires_at_ms = tx["revocationDate"].as_i64();
        g.auto_renew = false;
        return Ok(g);
    }
    match kind {
        "Non-Consumable" => {
            // Achat unique : sans échéance.
            g.auto_renew = false;
            g.period = Some("once".into());
        }
        "Non-Renewing Subscription" => {
            g.auto_renew = false;
            g.expires_at_ms = expires;
            if expires.is_some_and(|e| e <= now) {
                g.state = "expired".into();
            }
        }
        _ => {
            g.expires_at_ms = expires;
            g.renews_at_ms = expires;
            let auto = renewal.and_then(|r| r["autoRenewStatus"].as_i64()).map(|s| s == 1).unwrap_or(true);
            g.auto_renew = auto;
            let trial = tx["offerType"].as_i64() == Some(1) && (tx["offerDiscountType"].as_str() == Some("FREE_TRIAL") || tx["price"].as_i64() == Some(0));
            let grace = renewal.and_then(|r| r["gracePeriodExpiresDate"].as_i64()).filter(|g| *g > now);
            let retrying = renewal.and_then(|r| r["isInBillingRetryPeriod"].as_bool()).unwrap_or(false);
            g.state = if expires.is_some_and(|e| e > now) {
                if trial {
                    g.trial_ends_at_ms = expires;
                    "trialing".into()
                } else if !auto {
                    g.cancel_at_ms = expires;
                    "cancelled".into()
                } else {
                    "active".into()
                }
            } else if let Some(gu) = grace {
                g.grace_until_ms = Some(gu);
                "grace".into()
            } else if retrying {
                "on_hold".into()
            } else {
                "expired".into()
            };
        }
    }
    Ok(g)
}

fn api_token(k: &AppleApiKey, bundle: &str, now_s: i64) -> ApiResult<String> {
    let mut h = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::ES256);
    h.kid = Some(k.key_id.clone());
    h.typ = Some("JWT".into());
    let claims = json!({ "iss": k.issuer_id, "iat": now_s, "exp": now_s + 1200, "aud": "appstoreconnect-v1", "bid": bundle });
    let key = jsonwebtoken::EncodingKey::from_ec_pem(k.private_key_pem.as_bytes()).map_err(|e| ApiError::internal(format!("clé App Store : {e}")))?;
    jsonwebtoken::encode(&h, &claims, &key).map_err(ApiError::internal)
}

/// Appel de l'App Store Server API (`path` après la base).
async fn api_get(st: &AppState, c: &AppleSettings, sandbox: bool, path: &str) -> ApiResult<Option<Value>> {
    let Some(k) = &c.api_key else { return Ok(None) };
    let base = if sandbox { &c.sandbox_api_base } else { &c.api_base };
    let token = api_token(k, &c.bundle_id, st.clock.now_ms() / 1000)?;
    let r = st.http.get(format!("{}{path}", base.trim_end_matches('/'))).bearer_auth(token).send().await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    match r.status().as_u16() {
        200 => Ok(Some(r.json().await.map_err(|e| ApiError::unavailable(e.to_string()))?)),
        404 => Err(invalid("transaction inconnue de l'App Store")),
        401 => Err(ApiError::unavailable("clé App Store refusée")),
        s => Err(ApiError::unavailable(format!("App Store Server API : {s}"))),
    }
}

/// Appel avec repli : production d'abord, puis Sandbox si la production répond 404
/// (recommandation d'Apple : un achat TestFlight ou Sandbox est inconnu de la production).
/// Renvoie la réponse et l'environnement qui l'a fournie (`true` : Sandbox).
async fn api_get_fallback(st: &AppState, c: &AppleSettings, prefer_sandbox: bool, path: &str) -> ApiResult<Option<(Value, bool)>> {
    if c.api_key.is_none() {
        return Ok(None);
    }
    let order = if prefer_sandbox { [true, false] } else { [false, true] };
    let mut last = None;
    for sandbox in order {
        if sandbox && !c.environments.iter().any(|e| e == "Sandbox") {
            continue;
        }
        match api_get(st, c, sandbox, path).await {
            Ok(Some(v)) => return Ok(Some((v, sandbox))),
            Ok(None) => return Ok(None),
            // 404 : essai de l'autre environnement ; toute autre erreur est remontée.
            Err(e) if e.code == "invalid_receipt" => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| invalid("transaction inconnue de l'App Store")))
}

/// Transaction par identifiant (`Get Transaction Info`), production puis Sandbox : JWS signé
/// et contenu vérifié.
pub async fn lookup_transaction(st: &AppState, c: &AppleSettings, id: &str) -> ApiResult<Option<(String, Value)>> {
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err(invalid("identifiant de transaction invalide"));
    }
    let Some((v, _)) = api_get_fallback(st, c, false, &format!("/inApps/v1/transactions/{id}")).await? else { return Ok(None) };
    let signed = v["signedTransactionInfo"].as_str().unwrap_or("").to_string();
    let tx = verify(c, &signed, st.clock.now_ms())?;
    Ok(Some((signed, tx)))
}

/// Statut faisant foi d'un abonnement (`getAllSubscriptionStatuses`) : dernière transaction et
/// information de renouvellement vérifiées.
async fn latest_status(st: &AppState, c: &AppleSettings, original: &str, sandbox: bool) -> ApiResult<Option<(Value, Option<Value>)>> {
    let Some((v, _)) = api_get_fallback(st, c, sandbox, &format!("/inApps/v1/subscriptions/{original}")).await? else { return Ok(None) };
    let now = st.clock.now_ms();
    for group in v["data"].as_array().cloned().unwrap_or_default() {
        for last in group["lastTransactions"].as_array().cloned().unwrap_or_default() {
            if last["originalTransactionId"].as_str() == Some(original) {
                let tx = verify(c, last["signedTransactionInfo"].as_str().unwrap_or(""), now)?;
                let renewal = match last["signedRenewalInfo"].as_str() {
                    Some(r) => Some(verify(c, r, now)?),
                    None => None,
                };
                return Ok(Some((tx, renewal)));
            }
        }
    }
    Ok(None)
}

/// Transaction envoyée par l'app (achat, « Restaurer ») : JWS vérifié ou identifiant résolu
/// par l'API ; lien au compte par `appAccountToken`.
pub async fn process_client_transaction(st: &AppState, user: Uuid, jws: Option<&str>, transaction_id: Option<&str>) -> ApiResult<Upsert> {
    let c = cfg(st)?;
    let now = st.clock.now_ms();
    let mut tx = match (jws, transaction_id) {
        (Some(j), _) => verify(c, j, now)?,
        (None, Some(id)) => lookup_transaction(st, c, id).await?.ok_or_else(|| ApiError::invalid("signed_transaction requis sans clé App Store"))?.1,
        _ => return Err(ApiError::invalid("signed_transaction ou transaction_id requis")),
    };
    check_app(c, &tx)?;
    let (mine, _) = super::account_ids(st, user).await?;
    if let Some(t) = tx["appAccountToken"].as_str().filter(|t| !t.is_empty()) {
        if t.parse::<Uuid>().ok() != Some(mine) {
            return Err(ApiError::conflict("purchase_linked_to_other_account", "achat fait avec un autre compte Dowze Note"));
        }
    }
    let mut renewal = None;
    if tx["type"].as_str().unwrap_or("Auto-Renewable Subscription") == "Auto-Renewable Subscription" {
        let original = tx["originalTransactionId"].as_str().unwrap_or("").to_string();
        let sandbox = tx["environment"].as_str() == Some("Sandbox");
        if let Some((latest, r)) = latest_status(st, c, &original, sandbox).await? {
            tx = latest;
            renewal = r;
        }
    }
    let g = transaction_to_grant(c, Subject::User(user), &tx, renewal.as_ref(), now, "client")?;
    upsert(st, g).await
}

/// « Restaurer » à partir d'identifiants de transaction (StoreKit 1 : `SKPaymentTransaction`
/// n'a pas de JWS) : chaque identifiant est résolu par l'App Store Server API, les doublons d'un
/// même achat (`originalTransactionId`) sont regroupés, puis chaque achat est traité une fois.
/// Idempotent : un achat déjà rattaché est simplement revérifié. 100 identifiants au plus.
pub async fn restore_transaction_ids(st: &AppState, user: Uuid, ids: &[String]) -> ApiResult<Vec<Value>> {
    let c = cfg(st)?;
    if c.api_key.is_none() {
        return Err(ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "unavailable", "clé App Store Server API absente (DOWZE_NOTE_APPLE_IAP_KEY_ID…)"));
    }
    let mut uniq: Vec<&String> = ids.iter().collect();
    uniq.sort();
    uniq.dedup();
    if uniq.len() > 100 {
        return Err(ApiError::invalid("100 transactions au plus"));
    }
    use futures::StreamExt;
    let looked: Vec<(String, ApiResult<Option<(String, Value)>>)> =
        futures::stream::iter(uniq.into_iter().cloned()).map(|id| async move { let r = lookup_transaction(st, c, &id).await; (id, r) }).buffered(4).collect().await;
    let mut results = Vec::new();
    // Achat → (transaction la plus récente, identifiants reçus).
    let mut groups: BTreeMap<String, (String, i64, Vec<String>)> = BTreeMap::new();
    for (id, r) in looked {
        match r {
            Ok(Some((signed, tx))) => {
                let original = tx["originalTransactionId"].as_str().unwrap_or(&id).to_string();
                let date = tx["signedDate"].as_i64().or(tx["purchaseDate"].as_i64()).unwrap_or(0);
                let e = groups.entry(original).or_insert_with(|| (signed.clone(), date, Vec::new()));
                if date > e.1 {
                    e.0 = signed;
                    e.1 = date;
                }
                e.2.push(id);
            }
            Ok(None) => results.push(json!({ "store": "apple", "transaction_id": id, "ok": false, "error": "unavailable" })),
            Err(e) => results.push(json!({ "store": "apple", "transaction_id": id, "ok": false, "error": e.code })),
        }
    }
    for (original, (signed, _, ids)) in groups {
        let r = process_client_transaction(st, user, Some(&signed), None).await;
        results.push(json!({ "store": "apple", "original_transaction_id": original, "transaction_ids": ids, "ok": r.is_ok(), "error": r.err().map(|e| e.code) }));
    }
    Ok(results)
}

/// Corps de `POST /v1/billing/apple/transactions`.
#[derive(Deserialize)]
pub struct SubmitBody {
    /// `Transaction.jwsRepresentation`.
    pub signed_transaction: Option<String>,
    /// Identifiant de transaction (résolu par l'App Store Server API).
    pub transaction_id: Option<String>,
}

/// `POST /v1/billing/apple/transactions` → droits.
pub async fn submit(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<SubmitBody>) -> ApiResult<Json<Value>> {
    let r = process_client_transaction(&st, user.user_id, b.signed_transaction.as_deref(), b.transaction_id.as_deref()).await?;
    Ok(Json(json!({ "grant_id": r.grant_id(), "entitlements": crate::entitlements::to_json(&st, user.user_id).await? })))
}

/// Corps des notifications v2.
#[derive(Deserialize)]
pub struct NotificationBody {
    /// JWS.
    #[serde(rename = "signedPayload")]
    pub signed_payload: String,
}

/// `POST /v1/billing/webhooks/apple` (App Store Server Notifications v2). 200 une fois traitée
/// (ou déjà vue) ; 400 si la signature est invalide (Apple réessaie).
pub async fn notification(State(st): State<AppState>, Json(b): Json<NotificationBody>) -> ApiResult<StatusCode> {
    let c = cfg(&st)?;
    let now = st.clock.now_ms();
    let n = verify_jws(&b.signed_payload, &c.trust, now).map_err(|e| ApiError::new(StatusCode::BAD_REQUEST, "invalid_signature", e))?;
    let uuid = n["notificationUUID"].as_str().unwrap_or("").to_string();
    if uuid.is_empty() || !first_seen(&st, "apple", &uuid, &n).await? {
        return Ok(StatusCode::OK);
    }
    let ty = n["notificationType"].as_str().unwrap_or("");
    let sub = n["subtype"].as_str().unwrap_or("");
    if ty == "TEST" {
        return Ok(StatusCode::OK);
    }
    let data = &n["data"];
    if data["bundleId"].as_str() != Some(c.bundle_id.as_str()) {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "invalid_request", "bundleId inattendu"));
    }
    let Some(stx) = data["signedTransactionInfo"].as_str() else { return Ok(StatusCode::OK) };
    let tx = verify(c, stx, now)?;
    let renewal = match data["signedRenewalInfo"].as_str() {
        Some(r) => Some(verify(c, r, now)?),
        None => None,
    };
    // Titulaire : `appAccountToken`, sinon l'octroi déjà connu.
    let original = tx["originalTransactionId"].as_str().unwrap_or("");
    let by_token = match tx["appAccountToken"].as_str().and_then(|t| t.parse::<Uuid>().ok()) {
        Some(t) => super::user_by_app_token(&st, t).await?,
        None => None,
    };
    let subject = match by_token {
        Some(u) => Subject::User(u),
        None => match super::find(&st, "apple", original).await? {
            Some(g) if g.subject_kind == "user" => Subject::User(g.subject_id),
            Some(g) => Subject::Org(g.subject_id),
            None => {
                tracing::info!(notification = ty, "App Store : achat non rattaché à un compte (restauration attendue)");
                return Ok(StatusCode::OK);
            }
        },
    };
    let mut g = transaction_to_grant(c, subject, &tx, renewal.as_ref(), now, &format!("apple:{ty}:{sub}"))?;
    g.event_at_ms = g.event_at_ms.max(n["signedDate"].as_i64().unwrap_or(0));
    match ty {
        "REFUND" => {
            g.state = "refunded".into();
            g.auto_renew = false;
        }
        "REVOKE" => {
            g.state = "revoked".into();
            g.auto_renew = false;
        }
        "EXPIRED" | "GRACE_PERIOD_EXPIRED" => g.state = "expired".into(),
        "DID_FAIL_TO_RENEW" if sub != "GRACE_PERIOD" && g.state != "grace" => g.state = "on_hold".into(),
        _ => {}
    }
    upsert(&st, g).await?;
    Ok(StatusCode::OK)
}

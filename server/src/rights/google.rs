//! Google Play Billing : `purchases.subscriptionsv2.get` (état faisant foi), accusé de réception
//! (`purchases.subscriptions.acknowledge`, sinon Google rembourse au bout de 3 jours),
//! notifications en temps réel (RTDN) reçues par un abonnement Pub/Sub **push**, lien au compte
//! par `obfuscatedExternalAccountId`.
//!
//! | Variable | Rôle |
//! |---|---|
//! | `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE` | nom du paquet (active le module) |
//! | `DOWZE_NOTE_GOOGLE_PLAY_SERVICE_ACCOUNT` | JSON du compte de service (ou chemin du fichier) ayant accès à l'API Play Developer |
//! | `DOWZE_NOTE_GOOGLE_PRODUCTS` | `produit[:offre_de_base]=plan:période,…` |
//! | `DOWZE_NOTE_GOOGLE_RTDN_AUDIENCE`, `DOWZE_NOTE_GOOGLE_RTDN_SERVICE_ACCOUNT` | authentification OIDC du push Pub/Sub (audience, compte de service émetteur) |
//! | `DOWZE_NOTE_GOOGLE_RTDN_TOKEN` | à défaut, jeton partagé dans l'URL de push (`?token=`) |
//! | `DOWZE_NOTE_GOOGLE_PLAY_API_BASE`, `DOWZE_NOTE_GOOGLE_RTDN_JWKS_URL` | points d'accès (essais) |

use std::collections::BTreeMap;

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{first_seen, product_map, transition, upsert, GrantInput, Subject, Upsert};
use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::JsonBody;
use crate::AppState;

/// Compte de service Google.
#[derive(Clone, Debug)]
pub struct ServiceAccount {
    /// `client_email`.
    pub client_email: String,
    /// `private_key` (PEM RSA).
    pub private_key_pem: String,
    /// `token_uri`.
    pub token_uri: String,
}

/// Réglages Google Play.
#[derive(Clone, Debug)]
pub struct GoogleSettings {
    /// Paquet.
    pub package_name: String,
    /// Produits.
    pub products: BTreeMap<String, (String, String)>,
    /// Compte de service.
    pub service_account: Option<ServiceAccount>,
    /// Base de l'API.
    pub api_base: String,
    /// Audience attendue du jeton OIDC Pub/Sub.
    pub rtdn_audience: Option<String>,
    /// Compte de service émetteur du push.
    pub rtdn_service_account: Option<String>,
    /// Clés publiques de Google (JWKS).
    pub rtdn_jwks_url: String,
    /// Jeton partagé (repli).
    pub rtdn_token: Option<String>,
}

impl GoogleSettings {
    /// Depuis l'environnement ; `None` sans `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE`.
    pub fn from_env() -> Option<GoogleSettings> {
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        let package_name = env("DOWZE_NOTE_GOOGLE_PLAY_PACKAGE")?;
        let sa = env("DOWZE_NOTE_GOOGLE_PLAY_SERVICE_ACCOUNT").and_then(|raw| {
            let text = if raw.trim_start().starts_with('{') { raw } else { std::fs::read_to_string(raw).ok()? };
            let v: Value = serde_json::from_str(&text).ok()?;
            Some(ServiceAccount {
                client_email: v["client_email"].as_str()?.into(),
                private_key_pem: v["private_key"].as_str()?.into(),
                token_uri: v["token_uri"].as_str().unwrap_or("https://oauth2.googleapis.com/token").into(),
            })
        });
        Some(GoogleSettings {
            package_name,
            products: product_map(&env("DOWZE_NOTE_GOOGLE_PRODUCTS").unwrap_or_default()),
            service_account: sa,
            api_base: env("DOWZE_NOTE_GOOGLE_PLAY_API_BASE").unwrap_or_else(|| "https://androidpublisher.googleapis.com".into()),
            rtdn_audience: env("DOWZE_NOTE_GOOGLE_RTDN_AUDIENCE"),
            rtdn_service_account: env("DOWZE_NOTE_GOOGLE_RTDN_SERVICE_ACCOUNT"),
            rtdn_jwks_url: env("DOWZE_NOTE_GOOGLE_RTDN_JWKS_URL").unwrap_or_else(|| "https://www.googleapis.com/oauth2/v3/certs".into()),
            rtdn_token: env("DOWZE_NOTE_GOOGLE_RTDN_TOKEN"),
        })
    }
}

fn cfg(st: &AppState) -> ApiResult<&GoogleSettings> {
    st.rights.settings.google.as_ref().ok_or_else(|| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "store_unconfigured", "Google Play non configuré sur cette instance"))
}

fn rfc3339_ms(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp_millis())
}

/// Jeton d'accès du compte de service (assertion JWT RS256, mis en cache).
async fn access_token(st: &AppState, c: &GoogleSettings) -> ApiResult<String> {
    let now = st.clock.now_ms();
    if let Some((t, exp)) = st.rights.google_token.lock().clone() {
        if exp > now + 60_000 {
            return Ok(t);
        }
    }
    let sa = c.service_account.as_ref().ok_or_else(|| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "store_unconfigured", "compte de service Google absent"))?;
    let iat = now / 1000;
    let claims = json!({ "iss": sa.client_email, "scope": "https://www.googleapis.com/auth/androidpublisher", "aud": sa.token_uri, "iat": iat, "exp": iat + 3600 });
    let key = jsonwebtoken::EncodingKey::from_rsa_pem(sa.private_key_pem.as_bytes()).map_err(|e| ApiError::internal(format!("clé Google : {e}")))?;
    let assertion = jsonwebtoken::encode(&jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256), &claims, &key).map_err(ApiError::internal)?;
    let body = url::form_urlencoded::Serializer::new(String::new()).append_pair("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer").append_pair("assertion", &assertion).finish();
    let r = st.http.post(&sa.token_uri).header("content-type", "application/x-www-form-urlencoded").body(body).send().await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    if !r.status().is_success() {
        return Err(ApiError::unavailable(format!("jeton Google refusé : {}", r.status())));
    }
    let v: Value = r.json().await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    let t = v["access_token"].as_str().ok_or_else(|| ApiError::unavailable("access_token absent"))?.to_string();
    *st.rights.google_token.lock() = Some((t.clone(), now + v["expires_in"].as_i64().unwrap_or(3600) * 1000));
    Ok(t)
}

/// `purchases.subscriptionsv2.get`.
async fn get_subscription(st: &AppState, c: &GoogleSettings, token: &str) -> ApiResult<Value> {
    let at = access_token(st, c).await?;
    let url = format!("{}/androidpublisher/v3/applications/{}/purchases/subscriptionsv2/tokens/{}", c.api_base.trim_end_matches('/'), c.package_name, token);
    let r = st.http.get(url).bearer_auth(at).send().await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    match r.status().as_u16() {
        200 => r.json().await.map_err(|e| ApiError::unavailable(e.to_string())),
        400 | 404 | 410 => Err(ApiError::unprocessable("invalid_purchase_token", "jeton d'achat inconnu ou expiré")),
        s => Err(ApiError::unavailable(format!("Play Developer API : {s}"))),
    }
}

/// Accusé de réception d'un abonnement.
async fn acknowledge(st: &AppState, c: &GoogleSettings, product: &str, token: &str) -> ApiResult<()> {
    let at = access_token(st, c).await?;
    let url = format!("{}/androidpublisher/v3/applications/{}/purchases/subscriptions/{}/tokens/{}:acknowledge", c.api_base.trim_end_matches('/'), c.package_name, product, token);
    let r = st.http.post(url).bearer_auth(at).json(&json!({})).send().await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    if !r.status().is_success() {
        return Err(ApiError::unavailable(format!("accusé de réception refusé : {}", r.status())));
    }
    Ok(())
}

/// Octroi déduit d'une ressource `SubscriptionPurchaseV2`.
pub fn subscription_to_grant(c: &GoogleSettings, subject: Subject, token: &str, v: &Value, now: i64, reason: &str) -> ApiResult<GrantInput> {
    let line = v["lineItems"].as_array().and_then(|a| a.first()).cloned().unwrap_or(Value::Null);
    let product = line["productId"].as_str().unwrap_or("");
    let base_plan = line["offerDetails"]["basePlanId"].as_str().unwrap_or("");
    let (plan, period) = c
        .products
        .get(&format!("{product}:{base_plan}"))
        .or_else(|| c.products.get(product))
        .cloned()
        .ok_or_else(|| ApiError::unprocessable("unknown_product", format!("produit inconnu : {product}")))?;
    let mut g = GrantInput::new(subject, &plan, "google", token, "active", reason);
    g.product_id = Some(product.into());
    g.period = Some(period);
    g.environment = Some(if v["testPurchase"].is_object() { "Sandbox".into() } else { "Production".into() });
    g.starts_at_ms = v["startTime"].as_str().and_then(rfc3339_ms);
    let expires = line["expiryTime"].as_str().and_then(rfc3339_ms);
    g.expires_at_ms = expires;
    g.auto_renew = line["autoRenewingPlan"]["autoRenewEnabled"].as_bool().unwrap_or(false);
    g.renews_at_ms = expires.filter(|_| g.auto_renew);
    let trial = line["offerPhase"]["freeTrial"].is_object();
    g.state = match v["subscriptionState"].as_str().unwrap_or("") {
        "SUBSCRIPTION_STATE_ACTIVE" if trial => {
            g.trial_ends_at_ms = expires;
            "trialing".into()
        }
        "SUBSCRIPTION_STATE_ACTIVE" if !g.auto_renew => {
            g.cancel_at_ms = expires;
            "cancelled".into()
        }
        "SUBSCRIPTION_STATE_ACTIVE" => "active".into(),
        "SUBSCRIPTION_STATE_IN_GRACE_PERIOD" => {
            g.grace_until_ms = expires.filter(|e| *e > now).or(Some(now));
            "grace".into()
        }
        "SUBSCRIPTION_STATE_ON_HOLD" => "on_hold".into(),
        "SUBSCRIPTION_STATE_PAUSED" => "paused".into(),
        "SUBSCRIPTION_STATE_CANCELED" => {
            g.cancel_at_ms = expires;
            if expires.is_some_and(|e| e > now) {
                "cancelled".into()
            } else {
                "expired".into()
            }
        }
        "SUBSCRIPTION_STATE_PENDING" => "pending".into(),
        _ => "expired".into(),
    };
    Ok(g)
}

/// Vérifie un achat auprès de Google et l'enregistre. `user` : appelant (achat, restauration) ;
/// `None` pour une notification (titulaire retrouvé par l'identifiant obscurci ou l'octroi).
pub async fn process_purchase(st: &AppState, user: Option<Uuid>, token: &str, product_hint: Option<&str>, reason: &str) -> ApiResult<Upsert> {
    let c = cfg(st)?;
    let _ = product_hint;
    let now = st.clock.now_ms();
    let v = get_subscription(st, c, token).await?;
    let obf = v["externalAccountIdentifiers"]["obfuscatedExternalAccountId"].as_str().filter(|s| !s.is_empty());
    let linked = v["linkedPurchaseToken"].as_str().filter(|s| !s.is_empty());
    let subject = match user {
        Some(u) => {
            let (_, mine) = super::account_ids(st, u).await?;
            if obf.is_some_and(|o| o != mine) {
                return Err(ApiError::conflict("purchase_linked_to_other_account", "achat fait avec un autre compte Dowze Note"));
            }
            Subject::User(u)
        }
        None => {
            let by_obf = match obf {
                Some(o) => super::user_by_obfuscated(st, o).await?,
                None => None,
            };
            match by_obf {
                Some(u) => Subject::User(u),
                None => {
                    let known = match super::find(st, "google", token).await? {
                        Some(g) => Some(g),
                        None => match linked {
                            Some(l) => super::find(st, "google", l).await?,
                            None => None,
                        },
                    };
                    match known {
                        Some(g) if g.subject_kind == "org" => Subject::Org(g.subject_id),
                        Some(g) => Subject::User(g.subject_id),
                        None => return Err(ApiError::not_found()),
                    }
                }
            }
        }
    };
    let g = subscription_to_grant(c, subject, token, &v, now, reason)?;
    let product = g.product_id.clone().unwrap_or_default();
    let live = matches!(g.state.as_str(), "active" | "trialing" | "grace" | "cancelled");
    let r = upsert(st, g).await?;
    // Changement d'offre : l'ancien jeton est remplacé.
    if let Some(l) = linked {
        transition(st, "google", l, "replaced", "google:linked_purchase", 0, |_| {}).await?;
    }
    if live && v["acknowledgementState"].as_str() == Some("ACKNOWLEDGEMENT_STATE_PENDING") {
        acknowledge(st, c, &product, token).await?;
    }
    Ok(r)
}

/// Référence d'un achat Google.
#[derive(Clone, Debug, Deserialize)]
pub struct PurchaseRef {
    /// Produit.
    pub product_id: Option<String>,
    /// Jeton d'achat.
    pub purchase_token: String,
}

/// `POST /v1/billing/google/purchases {product_id, purchase_token}` → droits.
pub async fn submit(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<PurchaseRef>) -> ApiResult<Json<Value>> {
    let r = process_purchase(&st, Some(user.user_id), &b.purchase_token, b.product_id.as_deref(), "client").await?;
    Ok(Json(json!({ "grant_id": r.grant_id(), "entitlements": crate::entitlements::to_json(&st, user.user_id).await? })))
}

/// Requête du push.
#[derive(Deserialize)]
pub struct PushQuery {
    /// Jeton partagé.
    pub token: Option<String>,
}

async fn verify_push_jwt(st: &AppState, c: &GoogleSettings, headers: &HeaderMap) -> Result<(), String> {
    let aud = c.rtdn_audience.as_deref().ok_or("audience non configurée")?;
    let bearer = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).ok_or("jeton absent")?;
    let header = jsonwebtoken::decode_header(bearer).map_err(|e| e.to_string())?;
    let now = st.clock.now_ms();
    let cached = st.rights.jwks.lock().clone().filter(|(_, at)| now - at < 3_600_000).map(|(k, _)| k);
    let keys: jsonwebtoken::jwk::JwkSet = match cached {
        Some(k) => k,
        None => {
            let k: jsonwebtoken::jwk::JwkSet = st.http.get(&c.rtdn_jwks_url).send().await.map_err(|e| e.to_string())?.json().await.map_err(|e| e.to_string())?;
            *st.rights.jwks.lock() = Some((k.clone(), now));
            k
        }
    };
    let jwk = header.kid.as_deref().and_then(|k| keys.find(k)).ok_or("clé inconnue")?;
    let key = jsonwebtoken::DecodingKey::from_jwk(jwk).map_err(|e| e.to_string())?;
    let mut v = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::RS256);
    v.set_audience(&[aud]);
    v.set_issuer(&["accounts.google.com", "https://accounts.google.com"]);
    let claims: Value = jsonwebtoken::decode(bearer, &key, &v).map_err(|e| e.to_string())?.claims;
    if let Some(email) = &c.rtdn_service_account {
        if claims["email"].as_str() != Some(email.as_str()) || claims["email_verified"] != true {
            return Err("compte de service émetteur inattendu".into());
        }
    }
    Ok(())
}

/// `POST /v1/billing/webhooks/google` : message Pub/Sub push `{message: {data, messageId}}`.
pub async fn rtdn(State(st): State<AppState>, Query(q): Query<PushQuery>, headers: HeaderMap, Json(body): Json<Value>) -> ApiResult<StatusCode> {
    let c = cfg(&st)?;
    let authed = if c.rtdn_audience.is_some() {
        verify_push_jwt(&st, c, &headers).await.map_err(|e| ApiError::new(StatusCode::UNAUTHORIZED, "unauthenticated", e))?;
        true
    } else {
        match (&c.rtdn_token, &q.token) {
            (Some(expected), Some(got)) => super::google_token_eq(expected, got),
            _ => false,
        }
    };
    if !authed {
        return Err(ApiError::new(StatusCode::UNAUTHORIZED, "unauthenticated", "notification non authentifiée"));
    }
    let msg = &body["message"];
    let id = msg["messageId"].as_str().or(msg["message_id"].as_str()).unwrap_or("").to_string();
    let data: Value = msg["data"].as_str().and_then(|d| STANDARD.decode(d).ok()).and_then(|b| serde_json::from_slice(&b).ok()).ok_or_else(|| ApiError::invalid("données Pub/Sub illisibles"))?;
    if data["packageName"].as_str() != Some(c.package_name.as_str()) {
        return Err(ApiError::invalid("paquet inattendu"));
    }
    if id.is_empty() || !first_seen(&st, "google", &id, &data).await? {
        return Ok(StatusCode::OK);
    }
    let r = if let Some(n) = data.get("subscriptionNotification") {
        let token = n["purchaseToken"].as_str().unwrap_or("");
        let ty = n["notificationType"].as_i64().unwrap_or(0);
        process_purchase(&st, None, token, n["subscriptionId"].as_str(), &format!("rtdn:{ty}")).await.map(|_| ())
    } else if let Some(n) = data.get("voidedPurchaseNotification") {
        let token = n["purchaseToken"].as_str().unwrap_or("");
        transition(&st, "google", token, "refunded", "rtdn:voided", data["eventTimeMillis"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0), |g| g.auto_renew = false).await.map(|_| ())
    } else {
        Ok(())
    };
    match r {
        Ok(()) => Ok(StatusCode::OK),
        // Compte inconnu : l'app enverra l'achat (ou « Restaurer ») ; ne pas faire réessayer Pub/Sub.
        Err(e) if e.status == StatusCode::NOT_FOUND || e.status == StatusCode::UNPROCESSABLE_ENTITY => Ok(StatusCode::OK),
        Err(e) => {
            // Faire réessayer Pub/Sub : l'événement n'est pas marqué comme traité.
            let _ = sqlx::query("delete from billing_events where event_id = $1").bind(format!("google:{id}")).execute(&st.db).await;
            Err(e)
        }
    }
}

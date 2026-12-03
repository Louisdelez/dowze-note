//! Sign in with Apple : compléments au parcours OIDC générique.
//!
//! - **Natif** (`POST /v1/auth/apple/native`) : l'app iOS envoie le jeton d'identité
//!   d'`ASAuthorizationAppleIDCredential` (audience = identifiant de l'app, déclaré dans
//!   `DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS`), le **nonce brut** dont elle a passé le SHA-256 hexadécimal
//!   à la requête, le code d'autorisation (échangé ici contre le jeton de rafraîchissement) et,
//!   à la première autorisation seulement, le nom.
//! - **Web** (`form_post`) : le nom arrive une fois dans le champ `user` (voir
//!   `routes::federated_login`).
//! - **Relais privé** : `is_private_email` est conservé ; les e-mails vers
//!   `@privaterelay.appleid.com` ne sont remis que si le domaine d'envoi est déclaré chez Apple
//!   (Certificates, Identifiers & Profiles → Sign in with Apple for Email Communication).
//! - **Révocation** : le jeton de rafraîchissement, chiffré, sert à appeler `/auth/revoke` à la
//!   suppression du compte et à la dissociation d'Apple (exigence App Store 5.1.1(v)).
//! - **Notifications serveur à serveur** (`POST /v1/auth/apple/notifications`) :
//!   `consent-revoked`, `account-delete`, `email-disabled`, `email-enabled`.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};
use crate::util::{decrypt, encrypt, JsonBody};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new().route("/v1/auth/apple/native", post(native)).route("/v1/auth/apple/notifications", post(notifications))
}

/// Nom transmis par Apple dans le champ `user` du `form_post` (première autorisation).
pub fn name_from_user_json(raw: &str) -> Option<String> {
    let v: Value = serde_json::from_str(raw).ok()?;
    let first = v.pointer("/name/firstName").and_then(Value::as_str).unwrap_or("").trim();
    let last = v.pointer("/name/lastName").and_then(Value::as_str).unwrap_or("").trim();
    let n = format!("{first} {last}").trim().to_string();
    (!n.is_empty()).then_some(n)
}

/// Enregistre (chiffré) le jeton de rafraîchissement d'une identité Apple.
pub async fn store_token(st: &AppState, subject: &str, refresh: Option<&str>, client_id: &str, private_email: bool) -> ApiResult<()> {
    let enc = refresh.filter(|t| !t.is_empty()).map(|t| encrypt(&st.cfg.data_key, t.as_bytes()));
    sqlx::query(
        "update federated_identities set refresh_token_enc = coalesce($2, refresh_token_enc),
         token_client_id = case when $2::bytea is null then token_client_id else $3 end, private_email = $4
         where provider = 'apple' and subject = $1",
    )
    .bind(subject)
    .bind(enc)
    .bind(client_id)
    .bind(private_email)
    .execute(&st.db)
    .await?;
    Ok(())
}

/// Révoque les jetons Apple de l'utilisateur (`subject` : une identité précise). Sans effet si
/// Apple n'est pas configuré ou si aucun jeton n'est connu. Renvoie `(révoqués, échecs)`.
pub async fn revoke_user(st: &AppState, user: Uuid, subject: Option<&str>) -> (u32, u32) {
    let Some(pr) = st.oidc.get("apple") else { return (0, 0) };
    let rows: Vec<(String, Option<Vec<u8>>, Option<String>)> = match sqlx::query_as(
        "select subject, refresh_token_enc, token_client_id from federated_identities where provider = 'apple' and user_id = $1 and ($2::text is null or subject = $2)",
    )
    .bind(user)
    .bind(subject)
    .fetch_all(&st.db)
    .await
    {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(error = %e, "Apple : lecture des jetons en échec");
            return (0, 1);
        }
    };
    let (mut ok, mut failed) = (0, 0);
    for (sub, enc, client) in rows {
        let Some(token) = enc.and_then(|b| decrypt(&st.cfg.data_key, &b)).map(|b| String::from_utf8_lossy(&b).into_owned()) else { continue };
        let client = client.unwrap_or_else(|| pr.cfg.client_id.clone());
        match pr.revoke(&token, &client, st.clock.now_ms() / 1000).await {
            Ok(()) => {
                ok += 1;
                let _ = sqlx::query("update federated_identities set refresh_token_enc = null where provider = 'apple' and subject = $1").bind(&sub).execute(&st.db).await;
            }
            Err(e) => {
                failed += 1;
                tracing::warn!(error = %e, "Apple : révocation du jeton en échec");
            }
        }
    }
    (ok, failed)
}

/// Corps de `POST /v1/auth/apple/native`.
#[derive(Deserialize)]
pub struct NativeBody {
    /// `ASAuthorizationAppleIDCredential.identityToken` (JWT).
    pub identity_token: String,
    /// `authorizationCode` (valable 5 minutes, à usage unique).
    pub authorization_code: Option<String>,
    /// Nonce **brut** ; la requête de l'app porte `sha256(nonce)` en hexadécimal.
    pub nonce: String,
    /// Identifiant de l'app (défaut : premier de `DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS`).
    pub client_id: Option<String>,
    /// `fullName.givenName` (première autorisation seulement).
    pub given_name: Option<String>,
    /// `fullName.familyName`.
    pub family_name: Option<String>,
    /// Appareil enregistré.
    pub device_id: Option<Uuid>,
}

async fn native(State(st): State<AppState>, JsonBody(b): JsonBody<NativeBody>) -> ApiResult<Json<Value>> {
    let pr = st.oidc.get("apple").ok_or_else(ApiError::not_found)?;
    let client = match &b.client_id {
        Some(c) if pr.cfg.native_client_ids.iter().any(|x| x == c) => c.clone(),
        Some(_) => return Err(ApiError::invalid("client_id non autorisé")),
        None => pr.cfg.native_client_ids.first().cloned().ok_or_else(|| ApiError::invalid("DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS non configuré"))?,
    };
    let unauthorized = |e: anyhow::Error| ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials", e.to_string());
    let identity = pr.verify_native_id_token(&b.identity_token, &client, &b.nonce).await.map_err(unauthorized)?;
    let refresh = match b.authorization_code.as_deref().filter(|c| !c.is_empty()) {
        Some(code) => {
            let (sub, rt) = pr.exchange_native_code(code, &client, st.clock.now_ms() / 1000).await.map_err(unauthorized)?;
            if sub != identity.subject {
                return Err(ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials", "code d'un autre compte Apple"));
            }
            rt
        }
        None => None,
    };
    let name = format!("{} {}", b.given_name.as_deref().unwrap_or("").trim(), b.family_name.as_deref().unwrap_or("").trim()).trim().to_string();
    let user_id = super::routes::user_for_identity(&st, "apple", &identity, (!name.is_empty()).then_some(name.as_str())).await?;
    store_token(&st, &identity.subject, refresh.as_deref(), &client, identity.private_email).await?;
    crate::rights::orgadmin::check_login(&st, user_id, &crate::rights::orgadmin::LoginMethod::Federated("apple".into())).await?;
    let mut r = super::login_response(&st, user_id, b.device_id).await?;
    r["apple"] = json!({ "private_email": identity.private_email });
    Ok(Json(r))
}

/// Corps des notifications serveur à serveur.
#[derive(Deserialize)]
pub struct NotificationBody {
    /// JWT signé par Apple.
    pub payload: String,
}

async fn notifications(State(st): State<AppState>, Json(b): Json<NotificationBody>) -> ApiResult<StatusCode> {
    let pr = st.oidc.get("apple").ok_or_else(ApiError::not_found)?;
    let mut auds = vec![pr.cfg.client_id.clone()];
    auds.extend(pr.cfg.native_client_ids.iter().cloned());
    let claims = pr.verify_jwt(&b.payload, &auds).await.map_err(|e| ApiError::new(StatusCode::BAD_REQUEST, "invalid_signature", e.to_string()))?;
    // `events` est une chaîne JSON (parfois un objet).
    let ev: Value = match &claims["events"] {
        Value::String(s) => serde_json::from_str(s).unwrap_or_default(),
        v => v.clone(),
    };
    let sub = ev["sub"].as_str().unwrap_or("").to_string();
    let user: Option<Uuid> = sqlx::query_scalar("select user_id from federated_identities where provider = 'apple' and subject = $1").bind(&sub).fetch_optional(&st.db).await?;
    let Some(user) = user else { return Ok(StatusCode::OK) };
    match ev["type"].as_str().unwrap_or("") {
        "email-disabled" | "email-enabled" => {
            sqlx::query("update federated_identities set email_disabled = $2 where provider = 'apple' and subject = $1").bind(&sub).bind(ev["type"] == "email-disabled").execute(&st.db).await?;
        }
        kind @ ("consent-revoked" | "account-delete") => {
            // L'utilisateur a retiré l'accès (ou supprimé son compte Apple) : identité dissociée,
            // sessions fermées ; compte Apple supprimé → suppression du compte Dowze Note programmée.
            sqlx::query("delete from federated_identities where provider = 'apple' and subject = $1").bind(&sub).execute(&st.db).await?;
            super::revoke_sessions(&st, super::RevokeFilter::User(user), "apple_consent_revoked").await?;
            if kind == "account-delete" {
                sqlx::query("update users set deletion_requested_at_ms = coalesce(deletion_requested_at_ms, $2) where user_id = $1 and deleted_at_ms is null").bind(user).bind(st.clock.now_ms()).execute(&st.db).await?;
                crate::compliance::record(&st, user, "erasure_requested", "apple", json!({ "reason": "account-delete" })).await;
            } else {
                crate::compliance::record(&st, user, "provider_unlinked", "apple", json!({ "reason": "consent-revoked" })).await;
            }
        }
        _ => {}
    }
    Ok(StatusCode::OK)
}

//! Connexion OAuth 2.0 + PKCE des calendriers Google et Microsoft, jetons chiffrés,
//! rafraîchissement avec rotation, révocation.

use std::collections::HashMap;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{load_conn, Conn, OAuthClient, SyncError};
use crate::auth::oidc::pkce_challenge;
use crate::auth::routes::CallbackParams;
use crate::error::{ApiError, ApiResult};
use crate::util::{decrypt, encrypt, new_id, random_token, unb64};
use crate::AppState;

const PURPOSE: &str = "calendar_sync";

/// URL de retour enregistrée chez le fournisseur.
pub fn redirect_uri(st: &AppState, provider: &str) -> String {
    format!("{}/v1/calendar/connections/{provider}/callback", st.cfg.public_url.trim_end_matches('/'))
}

/// `POST /v1/calendar/connections/{provider}/start` → `{authorize_url}`.
pub async fn start(st: &AppState, user: Uuid, provider: &str, return_to: Option<String>) -> ApiResult<Json<Value>> {
    let c = st.calsync.settings.oauth(provider).ok_or_else(ApiError::not_found)?;
    let state = random_token();
    let verifier = random_token();
    sqlx::query("insert into oauth_states (state, purpose, provider, nonce, pkce_verifier, return_to, user_id, expires_at_ms) values ($1,$2,$3,'',$4,$5,$6,$7)")
        .bind(&state)
        .bind(PURPOSE)
        .bind(provider)
        .bind(&verifier)
        .bind(return_to)
        .bind(user)
        .bind(st.clock.now_ms() + 600_000)
        .execute(&st.db)
        .await?;
    let mut u = url::Url::parse(&c.auth_url).map_err(|e| ApiError::internal(e.to_string()))?;
    {
        let mut q = u.query_pairs_mut();
        q.append_pair("response_type", "code")
            .append_pair("client_id", &c.client_id)
            .append_pair("redirect_uri", &redirect_uri(st, provider))
            .append_pair("scope", &c.scopes)
            .append_pair("state", &state)
            .append_pair("code_challenge", &pkce_challenge(&verifier))
            .append_pair("code_challenge_method", "S256");
        if provider == "google" {
            // Jeton de rafraîchissement : hors ligne + consentement explicite.
            q.append_pair("access_type", "offline").append_pair("prompt", "consent").append_pair("include_granted_scopes", "true");
        } else {
            q.append_pair("response_mode", "query").append_pair("prompt", "select_account");
        }
    }
    Ok(Json(json!({ "authorize_url": u.to_string() })))
}

#[derive(Deserialize, Default)]
struct TokenResp {
    access_token: Option<String>,
    expires_in: Option<i64>,
    refresh_token: Option<String>,
    scope: Option<String>,
    id_token: Option<String>,
    error: Option<String>,
}

async fn token_request(st: &AppState, c: &OAuthClient, mut form: HashMap<&'static str, String>) -> Result<TokenResp, SyncError> {
    form.insert("client_id", c.client_id.clone());
    if let Some(s) = &c.client_secret {
        form.insert("client_secret", s.clone());
    }
    let body = {
        let mut ser = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in &form {
            ser.append_pair(k, v);
        }
        ser.finish()
    };
    let r = st.http.post(&c.token_url).header("content-type", "application/x-www-form-urlencoded").header("accept", "application/json").body(body).send().await?;
    let status = r.status();
    let t: TokenResp = r.json().await.unwrap_or_default();
    if !status.is_success() {
        return Err(match t.error.as_deref() {
            Some("invalid_grant") | Some("unauthorized_client") => SyncError::Revoked,
            Some(e) => SyncError::Other(format!("jeton refusé : {e}")),
            None => SyncError::Other(format!("jeton refusé : {status}")),
        });
    }
    Ok(t)
}

fn id_token_email(id_token: &str) -> Option<String> {
    // Jeton reçu directement du point de jeton en TLS : l'émetteur est authentifié par TLS
    // (OpenID Connect Core §3.1.3.7) ; seule l'adresse est lue, pour l'affichage.
    let payload = id_token.split('.').nth(1)?;
    let v: Value = serde_json::from_slice(&unb64(payload.trim_end_matches('='))?).ok()?;
    v["email"].as_str().or(v["preferred_username"].as_str()).map(|s| s.to_lowercase())
}

async fn account_email(st: &AppState, provider: &str, access: &str) -> Option<String> {
    let s = &st.calsync.settings;
    let (url, field) = match provider {
        "google" => (format!("{}/users/me/calendarList/primary", s.google_api_base), "id"),
        _ => (format!("{}/me", s.graph_api_base), "mail"),
    };
    let v: Value = st.http.get(url).bearer_auth(access).send().await.ok()?.json().await.ok()?;
    v[field].as_str().or(v["userPrincipalName"].as_str()).map(|s| s.to_lowercase())
}

fn has_calendar_scope(provider: &str, scope: Option<&str>) -> bool {
    // Sans champ `scope`, la portée demandée est accordée (RFC 6749 §5.1).
    let Some(scope) = scope else { return true };
    let s = scope.to_lowercase();
    match provider {
        "google" => s.contains("/auth/calendar"),
        _ => s.contains("calendars.read"),
    }
}

fn redirect_target(st: &AppState, return_to: Option<String>, error: Option<&str>) -> String {
    let base = return_to.filter(|r| st.cfg.oauth_redirect_prefixes.iter().any(|p| r.starts_with(p.as_str()))).unwrap_or_else(|| "dowze-note://calendar-connected".into());
    match error {
        Some(e) => {
            let sep = if base.contains('?') { '&' } else { '?' };
            format!("{base}{sep}error={}", url::form_urlencoded::byte_serialize(e.as_bytes()).collect::<String>())
        }
        None => base,
    }
}

/// Retour du fournisseur : échange du code, compte, portées, connexion enregistrée (ou mise à
/// jour si le même compte est reconnecté), synchronisation initiale lancée.
pub async fn finish(st: &AppState, provider: &str, p: CallbackParams) -> ApiResult<Response> {
    let c = st.calsync.settings.oauth(provider).ok_or_else(ApiError::not_found)?.clone();
    let row: Option<(String, String, Option<String>, Option<Uuid>)> = sqlx::query_as(
        "delete from oauth_states where state = $1 and purpose = $2 and expires_at_ms > $3 returning provider, pkce_verifier, return_to, user_id",
    )
    .bind(&p.state)
    .bind(PURPOSE)
    .bind(st.clock.now_ms())
    .fetch_optional(&st.db)
    .await?;
    let Some((prov, verifier, return_to, Some(user))) = row else { return Err(ApiError::invalid("état inconnu ou expiré")) };
    if prov != provider {
        return Err(ApiError::invalid("fournisseur incohérent"));
    }
    if let Some(e) = p.error {
        // Consentement refusé : `error(scopeDeclined)` côté client.
        let code = if e == "access_denied" { "scope_declined" } else { "provider_error" };
        return Ok(Redirect::to(&redirect_target(st, return_to, Some(code))).into_response());
    }
    let code = p.code.ok_or_else(|| ApiError::invalid("code absent"))?;
    let mut form = HashMap::new();
    form.insert("grant_type", "authorization_code".to_string());
    form.insert("code", code);
    form.insert("redirect_uri", redirect_uri(st, provider));
    form.insert("code_verifier", verifier);
    let t = token_request(st, &c, form).await.map_err(|e| ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials", e.to_string()))?;
    let access = t.access_token.clone().ok_or_else(|| ApiError::invalid("access_token absent"))?;
    let email = match t.id_token.as_deref().and_then(id_token_email) {
        Some(e) => Some(e),
        None => account_email(st, provider, &access).await,
    }
    .unwrap_or_default();
    let health = if has_calendar_scope(provider, t.scope.as_deref()) { "healthy" } else { "no_access" };
    let now = st.clock.now_ms();
    let key = &st.cfg.data_key;
    let access_enc = encrypt(key, access.as_bytes());
    let exp = now + t.expires_in.unwrap_or(3600) * 1000;
    let existing: Option<(Uuid, Option<Vec<u8>>)> =
        sqlx::query_as("select connection_id, refresh_token_enc from calendar_connections where user_id = $1 and provider = $2 and account_email = $3 and managed").bind(user).bind(provider).bind(&email).fetch_optional(&st.db).await?;
    let id = match existing {
        Some((id, old_refresh)) => {
            let refresh = t.refresh_token.as_ref().map(|r| encrypt(key, r.as_bytes())).or(old_refresh);
            sqlx::query("update calendar_connections set refresh_token_enc = $2, access_token_enc = $3, access_expires_at_ms = $4, health = $5, scopes = $6, last_error = null, dirty = true where connection_id = $1")
                .bind(id)
                .bind(refresh)
                .bind(&access_enc)
                .bind(exp)
                .bind(health)
                .bind(t.scope.clone().unwrap_or_else(|| c.scopes.clone()))
                .execute(&st.db)
                .await?;
            id
        }
        None => {
            let refresh = t.refresh_token.as_ref().ok_or_else(|| ApiError::invalid("jeton de rafraîchissement absent (consentement hors ligne requis)"))?;
            let id = new_id();
            sqlx::query(
                "insert into calendar_connections (connection_id, user_id, provider, account_email, health, scopes, refresh_token_enc, access_token_enc, access_expires_at_ms, created_at_ms, managed, dirty)
                 values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,true,true)",
            )
            .bind(id)
            .bind(user)
            .bind(provider)
            .bind(&email)
            .bind(health)
            .bind(t.scope.clone().unwrap_or_else(|| c.scopes.clone()))
            .bind(encrypt(key, refresh.as_bytes()))
            .bind(&access_enc)
            .bind(exp)
            .bind(now)
            .execute(&st.db)
            .await?;
            id
        }
    };
    st.calendar_cache.0.remove(&user);
    if health == "healthy" {
        super::spawn_after_connect(st, id);
    }
    let err = (health != "healthy").then_some("no_access");
    Ok(Redirect::to(&redirect_target(st, return_to, err)).into_response())
}

/// Jeton d'accès valide (rafraîchi s'il expire dans moins d'une minute, ou si `force`).
pub async fn access_token(st: &AppState, conn: &Conn, force: bool) -> Result<String, SyncError> {
    let now = st.clock.now_ms();
    let key = &st.cfg.data_key;
    if !force {
        // Relu en base : une autre tâche a pu le rafraîchir.
        if let Some(c) = load_conn(st, conn.connection_id).await? {
            if let (Some(enc), Some(exp)) = (&c.access_token_enc, c.access_expires_at_ms) {
                if exp > now + 60_000 {
                    if let Some(t) = decrypt(key, enc) {
                        return Ok(String::from_utf8_lossy(&t).into_owned());
                    }
                }
            }
        }
    }
    let c = st.calsync.settings.oauth(&conn.provider).ok_or_else(|| SyncError::Other("fournisseur non configuré".into()))?.clone();
    let current = load_conn(st, conn.connection_id).await?.unwrap_or_else(|| conn.clone());
    let refresh = current.refresh_token_enc.as_deref().and_then(|e| decrypt(key, e)).map(|b| String::from_utf8_lossy(&b).into_owned()).ok_or(SyncError::Revoked)?;
    let mut form = HashMap::new();
    form.insert("grant_type", "refresh_token".to_string());
    form.insert("refresh_token", refresh);
    if conn.provider == "microsoft" {
        form.insert("scope", c.scopes.clone());
    }
    let t = token_request(st, &c, form).await?;
    let access = t.access_token.ok_or_else(|| SyncError::Other("access_token absent".into()))?;
    let exp = now + t.expires_in.unwrap_or(3600) * 1000;
    // Rotation : un nouveau jeton de rafraîchissement remplace l'ancien.
    let new_refresh = t.refresh_token.map(|r| encrypt(key, r.as_bytes()));
    sqlx::query("update calendar_connections set access_token_enc = $2, access_expires_at_ms = $3, refresh_token_enc = coalesce($4, refresh_token_enc) where connection_id = $1")
        .bind(conn.connection_id)
        .bind(encrypt(key, access.as_bytes()))
        .bind(exp)
        .bind(new_refresh)
        .execute(&st.db)
        .await?;
    if let Some(scope) = t.scope.as_deref() {
        if !has_calendar_scope(&conn.provider, Some(scope)) {
            return Err(SyncError::NoAccess);
        }
    }
    Ok(access)
}

/// Révocation du jeton chez le fournisseur (Google ; Microsoft n'a pas de point de révocation :
/// l'utilisateur retire l'accès depuis son compte, `calendarMicrosoftRevokeHint*`).
pub async fn revoke(st: &AppState, conn: &Conn) {
    let Some(url) = st.calsync.settings.oauth(&conn.provider).and_then(|c| c.revoke_url.clone()) else { return };
    let Some(refresh) = conn.refresh_token_enc.as_deref().and_then(|e| decrypt(&st.cfg.data_key, e)) else { return };
    let body = url::form_urlencoded::Serializer::new(String::new()).append_pair("token", &String::from_utf8_lossy(&refresh)).finish();
    if let Err(e) = st.http.post(url).header("content-type", "application/x-www-form-urlencoded").body(body).send().await {
        tracing::warn!(error = %e, "révocation du jeton de calendrier en échec");
    }
}

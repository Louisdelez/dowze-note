//! Comptes Supabase : quand `DOWZE_NOTE_SUPABASE_AUTH_URL` est configurée, l'inscription et la
//! connexion par mot de passe passent par **Supabase Auth (GoTrue)**, partagé par tous les projets
//! du serveur. Le compte de référence est `auth.users` ; Dowze Note garde une fiche locale (`users`)
//! reliée par `federated_identities (provider = 'supabase', subject = <id Supabase>)`, puis émet
//! ses propres jetons (synchronisation, appareils) comme pour toute autre connexion.
//!
//! - Inscription : `POST /admin/users` (clé `service_role`, adresse confirmée d'office : le serveur
//!   envoie lui-même son e-mail de vérification) ; adresse déjà connue de Supabase → 409.
//! - Connexion : `POST /token?grant_type=password` ; refus → 401 `invalid_credentials`.
//! - Nouveau mot de passe : `PUT /admin/users/{id}`.

use axum::http::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};
use crate::AppState;

/// Identité Supabase.
pub struct SupabaseUser {
    /// `auth.users.id`.
    pub id: String,
    /// Adresse.
    pub email: String,
    /// Nom affiché (`user_metadata.display_name` ou `full_name`).
    pub display_name: String,
}

/// Supabase Auth est-il configuré ?
pub fn enabled(st: &AppState) -> bool {
    st.cfg.supabase_auth_url.is_some()
}

fn base(st: &AppState) -> ApiResult<&str> {
    st.cfg.supabase_auth_url.as_deref().ok_or_else(|| ApiError::unavailable("Supabase Auth non configuré"))
}

fn parse_user(v: &Value) -> ApiResult<SupabaseUser> {
    let id = v["id"].as_str().ok_or_else(|| ApiError::internal("réponse Supabase sans id"))?.to_string();
    let email = v["email"].as_str().unwrap_or_default().to_lowercase();
    let meta = &v["user_metadata"];
    let display_name = meta["display_name"].as_str().or_else(|| meta["full_name"].as_str()).or_else(|| meta["name"].as_str()).unwrap_or_default().to_string();
    Ok(SupabaseUser { id, email, display_name })
}

/// Crée le compte Supabase (adresse confirmée).
pub async fn create(st: &AppState, email: &str, password: &str, display_name: &str) -> ApiResult<SupabaseUser> {
    let key = st.cfg.supabase_service_key.as_deref().ok_or_else(|| ApiError::unavailable("clé Supabase absente"))?;
    let r = st
        .http
        .post(format!("{}/admin/users", base(st)?))
        .bearer_auth(key)
        .header("apikey", key)
        .json(&json!({
            "email": email,
            "password": password,
            "email_confirm": true,
            "user_metadata": { "display_name": display_name, "signup_app": "dowze-note" },
        }))
        .send()
        .await
        .map_err(|e| ApiError::unavailable(format!("Supabase injoignable : {e}")))?;
    let status = r.status();
    let body: Value = r.json().await.unwrap_or(Value::Null);
    if status.is_success() {
        return parse_user(&body);
    }
    let code = body["error_code"].as_str().or_else(|| body["code"].as_str()).unwrap_or_default();
    let msg = body["msg"].as_str().or_else(|| body["message"].as_str()).unwrap_or_default().to_string();
    if code == "email_exists" || msg.contains("already been registered") {
        return Err(ApiError::conflict("email_exists", "un compte existe déjà avec cette adresse : connectez-vous"));
    }
    if code == "weak_password" || status == StatusCode::UNPROCESSABLE_ENTITY {
        return Err(ApiError::invalid(if msg.is_empty() { "inscription refusée".into() } else { msg }));
    }
    Err(ApiError::internal(format!("Supabase /admin/users {status} {code}")))
}

/// Vérifie le mot de passe auprès de Supabase.
pub async fn password_login(st: &AppState, email: &str, password: &str) -> ApiResult<SupabaseUser> {
    let mut req = st
        .http
        .post(format!("{}/token?grant_type=password", base(st)?))
        .json(&json!({ "email": email, "password": password }));
    if let Some(key) = st.cfg.supabase_service_key.as_deref() {
        req = req.header("apikey", key);
    }
    let r = req.send().await.map_err(|e| ApiError::unavailable(format!("Supabase injoignable : {e}")))?;
    let status = r.status();
    let body: Value = r.json().await.unwrap_or(Value::Null);
    if status.is_success() {
        return parse_user(&body["user"]);
    }
    if status == StatusCode::TOO_MANY_REQUESTS {
        return Err(ApiError::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited", "trop de tentatives, réessayez dans quelques minutes").retry_after(60_000));
    }
    if status.is_client_error() {
        if body["error_code"].as_str() == Some("email_not_confirmed") {
            return Err(ApiError::new(StatusCode::UNAUTHORIZED, "email_not_confirmed", "adresse e-mail pas encore confirmée"));
        }
        return Err(ApiError::invalid_credentials());
    }
    Err(ApiError::internal(format!("Supabase /token {status}")))
}

/// Change le mot de passe Supabase d'un utilisateur local.
pub async fn set_password(st: &AppState, user_id: Uuid, password: &str) -> ApiResult<()> {
    let key = st.cfg.supabase_service_key.as_deref().ok_or_else(|| ApiError::unavailable("clé Supabase absente"))?;
    let sub: Option<String> = sqlx::query_scalar("select subject from federated_identities where provider = 'supabase' and user_id = $1")
        .bind(user_id)
        .fetch_optional(&st.db)
        .await?;
    let Some(sub) = sub else { return Err(ApiError::invalid("compte non relié à Supabase")) };
    let r = st
        .http
        .put(format!("{}/admin/users/{sub}", base(st)?))
        .bearer_auth(key)
        .header("apikey", key)
        .json(&json!({ "password": password }))
        .send()
        .await
        .map_err(|e| ApiError::unavailable(format!("Supabase injoignable : {e}")))?;
    if r.status().is_success() {
        Ok(())
    } else if r.status().is_client_error() {
        Err(ApiError::invalid("mot de passe refusé par Supabase"))
    } else {
        Err(ApiError::internal(format!("Supabase PUT /admin/users {}", r.status())))
    }
}

/// Fiche locale reliée au compte Supabase (créée à la première connexion).
pub async fn link_user(st: &AppState, su: &SupabaseUser) -> ApiResult<Uuid> {
    if let Some(uid) = sqlx::query_scalar::<_, Uuid>("select user_id from federated_identities where provider = 'supabase' and subject = $1")
        .bind(&su.id)
        .fetch_optional(&st.db)
        .await?
    {
        return Ok(uid);
    }
    let email = crate::util::normalize_email(&su.email).ok_or_else(|| ApiError::invalid("invalid_email"))?;
    let existing: Option<Uuid> = sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(&email).fetch_optional(&st.db).await?;
    let uid = match existing {
        Some(u) => u,
        None => match super::create_user(st, &email, &su.display_name, None, true).await {
            Ok(u) => u,
            // Course entre deux connexions simultanées : la fiche vient d'être créée.
            Err(_) => sqlx::query_scalar("select user_id from users where email = $1").bind(&email).fetch_one(&st.db).await?,
        },
    };
    sqlx::query("insert into federated_identities (provider, subject, user_id, email, created_at_ms) values ('supabase',$1,$2,$3,$4) on conflict do nothing")
        .bind(&su.id)
        .bind(uid)
        .bind(&email)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    sqlx::query("update users set email_verified = true where user_id = $1").bind(uid).execute(&st.db).await?;
    Ok(uid)
}

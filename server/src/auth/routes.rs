//! Routes d'authentification (§2.1, §2.2) : mot de passe, lien magique, fédération OIDC,
//! OAuth 2.1 + PKCE pour les applications natives.

use axum::extract::{Form, Path, Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::oidc::pkce_challenge;
use super::{create_user, issue_tokens, login_response, refresh_tokens, revoke_sessions, AuthUser, RevokeFilter};
use crate::error::{ApiError, ApiResult};
use crate::util::{hash_token, normalize_email, random_token, JsonBody};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/auth/providers", get(providers))
        .route("/v1/auth/register", post(register))
        .route("/v1/auth/login", post(login))
        .route("/v1/auth/refresh", post(refresh))
        .route("/v1/auth/logout", post(logout))
        .route("/v1/auth/email/verify", post(verify_email))
        .route("/v1/auth/password/reset", post(password_reset))
        .route("/v1/auth/magic-link", post(magic_link))
        .route("/v1/auth/magic-link/verify", post(magic_verify))
        .route("/v1/auth/magic-link/callback", get(magic_callback))
        .route("/v1/auth/federated/{provider}/start", get(federated_start))
        .route("/v1/auth/federated/{provider}/callback", get(federated_callback_get).post(federated_callback_post))
        .route("/v1/oauth/authorize", get(oauth_authorize))
        .route("/v1/oauth/token", post(oauth_token))
}

async fn hash_password(pw: String) -> ApiResult<String> {
    tokio::task::spawn_blocking(move || {
        use argon2::password_hash::{rand_core::OsRng, PasswordHasher, SaltString};
        let salt = SaltString::generate(&mut OsRng);
        argon2::Argon2::default().hash_password(pw.as_bytes(), &salt).map(|h| h.to_string())
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::internal)
}

async fn check_password(pw: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || {
        use argon2::password_hash::{PasswordHash, PasswordVerifier};
        PasswordHash::new(&hash).map(|h| argon2::Argon2::default().verify_password(pw.as_bytes(), &h).is_ok()).unwrap_or(false)
    })
    .await
    .unwrap_or(false)
}

/// Crée un jeton à usage unique envoyé par e-mail.
pub async fn create_auth_token(state: &AppState, kind: &str, email: &str, user_id: Option<Uuid>, data: Value, ttl_ms: i64) -> ApiResult<String> {
    let t = random_token();
    sqlx::query("insert into auth_tokens (token_hash, kind, user_id, email, data, expires_at_ms) values ($1,$2,$3,$4,$5,$6)")
        .bind(hash_token(&t))
        .bind(kind)
        .bind(user_id)
        .bind(email)
        .bind(data)
        .bind(state.clock.now_ms() + ttl_ms)
        .execute(&state.db)
        .await?;
    Ok(t)
}

/// Consomme un jeton à usage unique : `(email, user_id, data)`.
pub async fn consume_auth_token(state: &AppState, kind: &str, token: &str) -> ApiResult<(String, Option<Uuid>, Value)> {
    let now = state.clock.now_ms();
    let row: Option<(String, Option<Uuid>, Value)> = sqlx::query_as(
        "update auth_tokens set used_at_ms = $3 where token_hash = $1 and kind = $2 and used_at_ms is null and expires_at_ms > $3 returning email, user_id, data",
    )
    .bind(hash_token(token))
    .bind(kind)
    .bind(now)
    .fetch_optional(&state.db)
    .await?;
    row.ok_or_else(|| ApiError::new(StatusCode::BAD_REQUEST, "invalid_request", "jeton invalide ou expiré"))
}

async fn providers(State(st): State<AppState>) -> Json<Value> {
    Json(json!({ "providers": st.oidc.names(), "magic_link": !super::supabase::enabled(&st), "password": true, "accounts": if super::supabase::enabled(&st) { "supabase" } else { "local" } }))
}

#[derive(Deserialize)]
struct RegisterBody {
    email: String,
    password: String,
    #[serde(default)]
    display_name: String,
    device_id: Option<Uuid>,
}

async fn register(State(st): State<AppState>, JsonBody(b): JsonBody<RegisterBody>) -> ApiResult<Response> {
    let email = normalize_email(&b.email).ok_or_else(|| ApiError::invalid("invalid_email"))?;
    if b.password.chars().count() < 8 {
        return Err(ApiError::invalid("mot de passe trop court (8 caractères au moins)"));
    }
    if super::supabase::enabled(&st) {
        let su = super::supabase::create(&st, &email, &b.password, b.display_name.trim()).await?;
        let user_id = super::supabase::link_user(&st, &su).await?;
        return Ok((StatusCode::CREATED, Json(login_response(&st, user_id, b.device_id).await?)).into_response());
    }
    let h = hash_password(b.password).await?;
    let user_id = create_user(&st, &email, &b.display_name, Some(h), false).await?;
    let t = create_auth_token(&st, "email_verify", &email, Some(user_id), json!({}), 7 * 86_400_000).await?;
    let link = format!("{}/v1/auth/email/verify?token={t}", st.cfg.public_url);
    let _ = crate::mailer::send(&st, &email, crate::mailer::Template::VerifyEmail { link }, None).await;
    Ok((StatusCode::CREATED, Json(login_response(&st, user_id, b.device_id).await?)).into_response())
}

#[derive(Deserialize)]
struct LoginBody {
    email: String,
    password: String,
    device_id: Option<Uuid>,
}

async fn login(State(st): State<AppState>, JsonBody(b): JsonBody<LoginBody>) -> ApiResult<Json<Value>> {
    let email = normalize_email(&b.email).ok_or_else(ApiError::invalid_credentials)?;
    if super::supabase::enabled(&st) {
        let su = super::supabase::password_login(&st, &email, &b.password).await?;
        let user_id = super::supabase::link_user(&st, &su).await?;
        return Ok(Json(login_response(&st, user_id, b.device_id).await?));
    }
    let row: Option<(Uuid, Option<String>)> = sqlx::query_as("select user_id, password_hash from users where email = $1 and deleted_at_ms is null")
        .bind(&email)
        .fetch_optional(&st.db)
        .await?;
    let Some((user_id, Some(hash))) = row else {
        // Même coût que la vérification pour ne pas révéler l'existence du compte.
        let _ = hash_password(b.password).await;
        return Err(ApiError::invalid_credentials());
    };
    if !check_password(b.password, hash).await {
        return Err(ApiError::invalid_credentials());
    }
    Ok(Json(login_response(&st, user_id, b.device_id).await?))
}

#[derive(Deserialize)]
struct RefreshBody {
    refresh_token: String,
}

async fn refresh(State(st): State<AppState>, JsonBody(b): JsonBody<RefreshBody>) -> ApiResult<Json<Value>> {
    let t = refresh_tokens(&st, &b.refresh_token).await?;
    Ok(Json(json!({ "tokens": t })))
}

#[derive(Deserialize)]
struct LogoutBody {
    refresh_token: Option<String>,
    #[serde(default)]
    wipe_device: bool,
}

async fn logout(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<LogoutBody>) -> ApiResult<StatusCode> {
    let _ = b.refresh_token;
    if b.wipe_device {
        if let Some(d) = user.device_id {
            revoke_sessions(&st, RevokeFilter::Device(d), "logout_wipe").await?;
            return Ok(StatusCode::NO_CONTENT);
        }
    }
    revoke_sessions(&st, RevokeFilter::Session(user.session_id), "logout").await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct TokenBody {
    token: String,
    new_password: Option<String>,
    email: Option<String>,
    device_id: Option<Uuid>,
}

async fn verify_email(State(st): State<AppState>, JsonBody(b): JsonBody<TokenBody>) -> ApiResult<StatusCode> {
    let (email, user_id, data) = match consume_auth_token(&st, "email_verify", &b.token).await {
        Ok(r) => r,
        Err(_) => consume_auth_token(&st, "recovery_email", &b.token).await?,
    };
    if data.get("recovery").is_some() {
        sqlx::query("update users set recovery_email = $2 where user_id = $1").bind(user_id).bind(&email).execute(&st.db).await?;
    } else {
        sqlx::query("update users set email_verified = true where user_id = $1").bind(user_id).execute(&st.db).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ResetBody {
    email: Option<String>,
    token: Option<String>,
    new_password: Option<String>,
}

async fn password_reset(State(st): State<AppState>, JsonBody(b): JsonBody<ResetBody>) -> ApiResult<StatusCode> {
    if let (Some(token), Some(pw)) = (b.token, b.new_password) {
        if pw.chars().count() < 8 {
            return Err(ApiError::invalid("mot de passe trop court"));
        }
        let (_, user_id, _) = consume_auth_token(&st, "password_reset", &token).await?;
        if super::supabase::enabled(&st) {
            let u = user_id.ok_or_else(|| ApiError::invalid("jeton invalide"))?;
            super::supabase::set_password(&st, u, &pw).await?;
            revoke_sessions(&st, RevokeFilter::User(u), "password_reset").await?;
            return Ok(StatusCode::NO_CONTENT);
        }
        let h = hash_password(pw).await?;
        sqlx::query("update users set password_hash = $2 where user_id = $1").bind(user_id).bind(h).execute(&st.db).await?;
        if let Some(u) = user_id {
            revoke_sessions(&st, RevokeFilter::User(u), "password_reset").await?;
        }
        return Ok(StatusCode::NO_CONTENT);
    }
    let email = b.email.as_deref().and_then(normalize_email).ok_or_else(|| ApiError::invalid("invalid_email"))?;
    let uid: Option<Uuid> = sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(&email).fetch_optional(&st.db).await?;
    if let Some(uid) = uid {
        let t = create_auth_token(&st, "password_reset", &email, Some(uid), json!({}), 3_600_000).await?;
        let link = format!("dowze-note://auth/reset?token={t}");
        let _ = crate::mailer::send(&st, &email, crate::mailer::Template::PasswordReset { link }, None).await;
    }
    // Réponse identique que le compte existe ou non.
    Ok(StatusCode::NO_CONTENT)
}

/// Paramètres OAuth natifs transportés d'un bout à l'autre du parcours.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
pub struct AppOAuth {
    /// Client.
    pub client_id: Option<String>,
    /// Redirection vers l'application.
    pub redirect_uri: Option<String>,
    /// Défi PKCE de l'application.
    pub code_challenge: Option<String>,
    /// État de l'application.
    pub state: Option<String>,
}

fn check_redirect(st: &AppState, uri: &str) -> ApiResult<()> {
    if st.cfg.oauth_redirect_prefixes.iter().any(|p| uri.starts_with(p.as_str())) {
        Ok(())
    } else {
        Err(ApiError::invalid("redirect_uri non autorisée"))
    }
}

/// Termine une connexion navigateur : code d'autorisation vers l'application.
pub(crate) async fn finish_browser_login(st: &AppState, user_id: Uuid, app: &AppOAuth) -> ApiResult<Response> {
    let redirect_uri = app.redirect_uri.clone().unwrap_or_else(|| "dowze-note://auth".into());
    check_redirect(st, &redirect_uri)?;
    super::cancel_pending_deletion(st, user_id).await?;
    let code = random_token();
    sqlx::query("insert into oauth_codes (code_hash, user_id, client_id, redirect_uri, code_challenge, expires_at_ms) values ($1,$2,$3,$4,$5,$6)")
        .bind(hash_token(&code))
        .bind(user_id)
        .bind(app.client_id.clone().unwrap_or_else(|| "dowze-note".into()))
        .bind(&redirect_uri)
        .bind(&app.code_challenge)
        .bind(st.clock.now_ms() + 120_000)
        .execute(&st.db)
        .await?;
    let mut u = url::Url::parse(&redirect_uri).map_err(|_| ApiError::invalid("redirect_uri invalide"))?;
    u.query_pairs_mut().append_pair("code", &code);
    if let Some(s) = &app.state {
        u.query_pairs_mut().append_pair("state", s);
    }
    Ok(Redirect::to(u.as_str()).into_response())
}

#[derive(Deserialize)]
struct MagicBody {
    email: String,
    #[serde(flatten)]
    app: AppOAuth,
}

async fn magic_link(State(st): State<AppState>, JsonBody(b): JsonBody<MagicBody>) -> ApiResult<StatusCode> {
    let email = normalize_email(&b.email).ok_or_else(|| ApiError::invalid("invalid_email"))?;
    if super::supabase::enabled(&st) {
        // Comptes Supabase : connexion par mot de passe uniquement (sinon fiche non reliée).
        return Err(ApiError::invalid("connexion par lien désactivée : utilisez e-mail et mot de passe"));
    }
    if let Some(r) = &b.app.redirect_uri {
        check_redirect(&st, r)?;
    }
    let t = create_auth_token(&st, "magic_link", &email, None, serde_json::to_value(&b.app)?, 15 * 60_000).await?;
    let link = format!("{}/v1/auth/magic-link/callback?token={t}", st.cfg.public_url);
    crate::mailer::send(&st, &email, crate::mailer::Template::SignIn { link }, None).await.map_err(ApiError::internal)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn user_for_email(st: &AppState, email: &str) -> ApiResult<Uuid> {
    let uid: Option<(Uuid, Option<i64>)> = sqlx::query_as("select user_id, deleted_at_ms from users where email = $1").bind(email).fetch_optional(&st.db).await?;
    match uid {
        Some((u, None)) => {
            sqlx::query("update users set email_verified = true where user_id = $1").bind(u).execute(&st.db).await?;
            Ok(u)
        }
        Some((_, Some(_))) => Err(ApiError::forbidden()),
        None => create_user(st, email, email.split('@').next().unwrap_or(""), None, true).await,
    }
}

async fn magic_verify(State(st): State<AppState>, JsonBody(b): JsonBody<TokenBody>) -> ApiResult<Json<Value>> {
    let _ = (&b.new_password, &b.email);
    let (email, _, _) = consume_auth_token(&st, "magic_link", &b.token).await?;
    let user_id = user_for_email(&st, &email).await?;
    Ok(Json(login_response(&st, user_id, b.device_id).await?))
}

#[derive(Deserialize)]
struct TokenQuery {
    token: String,
}

async fn magic_callback(State(st): State<AppState>, Query(q): Query<TokenQuery>) -> ApiResult<Response> {
    // Sans paramètres OAuth : l'application ouvre `dowze-note://auth/magic` et appelle `/verify`.
    let row: Option<(Value,)> = sqlx::query_as("select data from auth_tokens where token_hash = $1 and kind = 'magic_link'")
        .bind(hash_token(&q.token))
        .fetch_optional(&st.db)
        .await?;
    let app: AppOAuth = row.and_then(|r| serde_json::from_value(r.0).ok()).unwrap_or_default();
    if app.redirect_uri.is_none() {
        return Ok(Redirect::to(&format!("dowze-note://auth/magic?token={}", q.token)).into_response());
    }
    let (email, _, _) = consume_auth_token(&st, "magic_link", &q.token).await?;
    let user_id = user_for_email(&st, &email).await?;
    finish_browser_login(&st, user_id, &app).await
}

#[derive(Deserialize)]
struct StartQuery {
    #[serde(flatten)]
    app: AppOAuth,
    return_to: Option<String>,
}

/// Démarre un parcours fédéré (connexion ou calendrier).
pub async fn start_federated(st: &AppState, provider: &str, purpose: &str, app: &AppOAuth, return_to: Option<String>, user_id: Option<Uuid>, scopes: Option<&str>) -> ApiResult<String> {
    let p = st.oidc.get(provider).ok_or_else(ApiError::not_found)?;
    let state = random_token();
    let nonce = random_token();
    let verifier = random_token();
    sqlx::query(
        "insert into oauth_states (state, purpose, provider, nonce, pkce_verifier, client_id, redirect_uri, code_challenge, app_state, return_to, user_id, expires_at_ms)
         values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
    )
    .bind(&state)
    .bind(purpose)
    .bind(provider)
    .bind(&nonce)
    .bind(&verifier)
    .bind(&app.client_id)
    .bind(&app.redirect_uri)
    .bind(&app.code_challenge)
    .bind(&app.state)
    .bind(return_to)
    .bind(user_id)
    .bind(st.clock.now_ms() + 600_000)
    .execute(&st.db)
    .await?;
    let cb = callback_url(st, provider, purpose);
    p.authorize_url(&cb, &state, &nonce, &verifier, scopes).await.map_err(|e| ApiError::unavailable(e.to_string()))
}

fn callback_url(st: &AppState, provider: &str, purpose: &str) -> String {
    if purpose == "calendar" {
        format!("{}/v1/calendar/connections/{provider}/callback", st.cfg.public_url)
    } else {
        format!("{}/v1/auth/federated/{provider}/callback", st.cfg.public_url)
    }
}

async fn federated_start(State(st): State<AppState>, Path(provider): Path<String>, Query(q): Query<StartQuery>) -> ApiResult<Response> {
    if let Some(r) = &q.app.redirect_uri {
        check_redirect(&st, r)?;
    }
    let url = start_federated(&st, &provider, "login", &q.app, q.return_to, None, None).await?;
    Ok(Redirect::to(&url).into_response())
}

/// Paramètres de retour du fournisseur.
#[derive(Deserialize)]
pub struct CallbackParams {
    /// Code.
    pub code: Option<String>,
    /// État.
    pub state: String,
    /// Erreur du fournisseur.
    pub error: Option<String>,
    /// Apple (`form_post`) : JSON `{"name":{"firstName","lastName"},"email"}`, transmis à la
    /// **première** autorisation seulement.
    #[serde(default)]
    pub user: Option<String>,
}

/// État de parcours relu au retour.
pub struct LoadedState {
    /// Fournisseur.
    pub provider: String,
    /// Paramètres OAuth de l'application.
    pub app: AppOAuth,
    /// Retour (calendrier).
    pub return_to: Option<String>,
    /// Utilisateur à l'origine (calendrier).
    pub user_id: Option<Uuid>,
    /// Identité vérifiée.
    pub identity: super::oidc::VerifiedIdentity,
}

/// Valide le retour d'un fournisseur.
pub async fn complete_federated(st: &AppState, provider: &str, purpose: &str, p: CallbackParams) -> ApiResult<LoadedState> {
    if let Some(e) = p.error {
        return Err(ApiError::invalid(format!("fournisseur : {e}")));
    }
    type Row = (String, String, String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<Uuid>);
    let row: Option<Row> = sqlx::query_as(
        "delete from oauth_states where state = $1 and purpose = $2 and expires_at_ms > $3
         returning provider, nonce, pkce_verifier, client_id, redirect_uri, code_challenge, app_state, return_to, user_id",
    )
    .bind(&p.state)
    .bind(purpose)
    .bind(st.clock.now_ms())
    .fetch_optional(&st.db)
    .await?;
    let Some((prov, nonce, verifier, client_id, redirect_uri, code_challenge, app_state, return_to, user_id)) = row else {
        return Err(ApiError::invalid("état inconnu ou expiré"));
    };
    if prov != provider {
        return Err(ApiError::invalid("fournisseur incohérent"));
    }
    let code = p.code.ok_or_else(|| ApiError::invalid("code absent"))?;
    let pr = st.oidc.get(provider).ok_or_else(ApiError::not_found)?;
    let identity = pr
        .exchange(&code, &callback_url(st, provider, purpose), &verifier, &nonce, st.clock.now_ms() / 1000)
        .await
        .map_err(|e| ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials", e.to_string()))?;
    Ok(LoadedState {
        provider: prov,
        app: AppOAuth { client_id, redirect_uri, code_challenge, state: app_state },
        return_to,
        user_id,
        identity,
    })
}

/// Compte d'une identité fédérée vérifiée : déjà liée, liée par e-mail vérifié, ou créée. Le
/// nom n'est utilisé qu'à la création (Apple ne le transmet qu'une fois) ou pour un nom vide ;
/// il ne remplace jamais un nom existant.
pub(crate) async fn user_for_identity(st: &AppState, provider: &str, identity: &super::oidc::VerifiedIdentity, name: Option<&str>) -> ApiResult<Uuid> {
    let now = st.clock.now_ms();
    let name = name.map(str::trim).filter(|n| !n.is_empty()).or(identity.name.as_deref()).map(|n| n.chars().take(100).collect::<String>());
    let existing: Option<Uuid> = sqlx::query_scalar("select user_id from federated_identities where provider = $1 and subject = $2")
        .bind(provider)
        .bind(&identity.subject)
        .fetch_optional(&st.db)
        .await?;
    let user_id = match existing {
        Some(u) => u,
        None => {
            let email = identity.email.as_deref().and_then(normalize_email).ok_or_else(|| ApiError::invalid("e-mail absent chez le fournisseur"))?;
            let by_email: Option<Uuid> = sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(&email).fetch_optional(&st.db).await?;
            let uid = match by_email {
                // Liaison automatique seulement si le fournisseur garantit l'adresse.
                Some(u) if identity.email_verified => u,
                Some(_) => return Err(ApiError::conflict("conflict_retry", "compte existant : connectez-vous puis liez ce fournisseur")),
                None => create_user(st, &email, name.as_deref().unwrap_or(""), None, identity.email_verified).await?,
            };
            sqlx::query("insert into federated_identities (provider, subject, user_id, email, created_at_ms, private_email) values ($1,$2,$3,$4,$5,$6) on conflict do nothing")
                .bind(provider)
                .bind(&identity.subject)
                .bind(uid)
                .bind(&identity.email)
                .bind(now)
                .bind(identity.private_email)
                .execute(&st.db)
                .await?;
            uid
        }
    };
    if let Some(n) = &name {
        sqlx::query("update users set display_name = $2 where user_id = $1 and display_name = ''").bind(user_id).bind(n).execute(&st.db).await?;
    }
    Ok(user_id)
}

async fn federated_login(st: AppState, provider: String, p: CallbackParams) -> ApiResult<Response> {
    let apple_user = p.user.clone();
    let s = complete_federated(&st, &provider, "login", p).await?;
    let name = apple_user.as_deref().and_then(super::apple::name_from_user_json);
    let user_id = user_for_identity(&st, &provider, &s.identity, name.as_deref()).await?;
    if provider == "apple" {
        let client_id = st.oidc.get("apple").map(|p| p.cfg.client_id.clone()).unwrap_or_default();
        super::apple::store_token(&st, &s.identity.subject, s.identity.refresh_token.as_deref(), &client_id, s.identity.private_email).await?;
    }
    // SSO imposé par l'organisation : seul le fournisseur exigé est accepté.
    crate::rights::orgadmin::check_login(&st, user_id, &crate::rights::orgadmin::LoginMethod::Federated(provider.clone())).await?;
    finish_browser_login(&st, user_id, &s.app).await
}

async fn federated_callback_get(State(st): State<AppState>, Path(provider): Path<String>, Query(p): Query<CallbackParams>) -> ApiResult<Response> {
    federated_login(st, provider, p).await
}

async fn federated_callback_post(State(st): State<AppState>, Path(provider): Path<String>, Form(p): Form<CallbackParams>) -> ApiResult<Response> {
    federated_login(st, provider, p).await
}

#[derive(Deserialize)]
struct AuthorizeQuery {
    client_id: String,
    redirect_uri: String,
    code_challenge: String,
    code_challenge_method: Option<String>,
    state: Option<String>,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

async fn oauth_authorize(State(st): State<AppState>, Query(q): Query<AuthorizeQuery>) -> ApiResult<Html<String>> {
    check_redirect(&st, &q.redirect_uri)?;
    if q.code_challenge_method.as_deref().unwrap_or("S256") != "S256" {
        return Err(ApiError::invalid("seul S256 est accepté"));
    }
    let mut params = url::form_urlencoded::Serializer::new(String::new());
    params.append_pair("client_id", &q.client_id).append_pair("redirect_uri", &q.redirect_uri).append_pair("code_challenge", &q.code_challenge);
    if let Some(s) = &q.state {
        params.append_pair("state", s);
    }
    let qs = params.finish();
    let buttons: String = st
        .oidc
        .names()
        .iter()
        .map(|p| format!("<p><a class=\"b\" href=\"/v1/auth/federated/{p}/start?{}\">Continuer avec {}</a></p>", esc(&qs), esc(p)))
        .collect();
    let page = format!(
        "<!doctype html><html lang=\"fr\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>Connexion à Dowze Note</title>\
<style>body{{font-family:system-ui;max-width:420px;margin:48px auto;padding:0 16px}}.b{{display:block;padding:10px;border:1px solid #888;border-radius:8px;text-align:center;text-decoration:none;color:inherit}}</style></head>\
<body><h1>Connexion à Dowze Note</h1>{buttons}<form id=\"m\"><p><input type=\"email\" name=\"email\" placeholder=\"Adresse e-mail\" required style=\"width:100%;padding:10px\"></p><p><button class=\"b\" style=\"width:100%\">Recevoir un lien de connexion</button></p></form><p id=\"r\"></p>\
<script>document.getElementById('m').onsubmit=async e=>{{e.preventDefault();const p=new URLSearchParams('{}');const b={{email:e.target.email.value,client_id:p.get('client_id'),redirect_uri:p.get('redirect_uri'),code_challenge:p.get('code_challenge'),state:p.get('state')}};\
const r=await fetch('/v1/auth/magic-link',{{method:'POST',headers:{{'content-type':'application/json','dowze-note-client':'web/0 (authorize)'}},body:JSON.stringify(b)}});document.getElementById('r').textContent=r.ok?'Lien envoyé, consultez votre messagerie.':'Échec de l\\'envoi.'}}</script></body></html>",
        qs.replace('\'', "%27")
    );
    Ok(Html(page))
}

#[derive(Deserialize)]
struct TokenForm {
    grant_type: String,
    code: Option<String>,
    code_verifier: Option<String>,
    redirect_uri: Option<String>,
    client_id: Option<String>,
    refresh_token: Option<String>,
    device_id: Option<Uuid>,
}

async fn oauth_token(State(st): State<AppState>, Form(f): Form<TokenForm>) -> ApiResult<Json<Value>> {
    match f.grant_type.as_str() {
        "refresh_token" => {
            let t = refresh_tokens(&st, f.refresh_token.as_deref().ok_or_else(|| ApiError::invalid("refresh_token"))?).await?;
            Ok(Json(serde_json::to_value(t)?))
        }
        "authorization_code" => {
            let code = f.code.ok_or_else(|| ApiError::invalid("code"))?;
            let now = st.clock.now_ms();
            let row: Option<(Uuid, String, String, Option<String>)> = sqlx::query_as(
                "update oauth_codes set used_at_ms = $2 where code_hash = $1 and used_at_ms is null and expires_at_ms > $2 returning user_id, client_id, redirect_uri, code_challenge",
            )
            .bind(hash_token(&code))
            .bind(now)
            .fetch_optional(&st.db)
            .await?;
            let Some((user_id, client_id, redirect_uri, challenge)) = row else { return Err(ApiError::invalid_credentials()) };
            if f.client_id.as_deref().is_some_and(|c| c != client_id) || f.redirect_uri.as_deref().is_some_and(|r| r != redirect_uri) {
                return Err(ApiError::invalid_credentials());
            }
            if let Some(ch) = challenge {
                let v = f.code_verifier.ok_or_else(ApiError::invalid_credentials)?;
                if pkce_challenge(&v) != ch {
                    return Err(ApiError::invalid_credentials());
                }
            }
            let t = issue_tokens(&st, user_id, f.device_id).await?;
            Ok(Json(serde_json::to_value(t)?))
        }
        _ => Err(ApiError::invalid("grant_type non pris en charge")),
    }
}

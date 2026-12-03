//! Authentification : jetons d'accès signés, sessions et jetons de rafraîchissement à rotation,
//! extracteur [`AuthUser`], création de compte.

pub mod apple;
pub mod oidc;
pub mod routes;
pub mod supabase;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use serde::Serialize;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};
use crate::util::{b64, hash_token, new_id, random_token, sign, unb64, verify_sig};
use crate::AppState;

/// Paire de jetons (§2.1).
#[derive(Debug, Serialize)]
pub struct Tokens {
    /// Jeton d'accès.
    pub access_token: String,
    /// Expiration.
    pub access_expires_at_ms: i64,
    /// Jeton long.
    pub refresh_token: String,
    /// Expiration du jeton long.
    pub refresh_expires_at_ms: i64,
}

/// Contenu d'un jeton d'accès vérifié.
#[derive(Clone, Copy, Debug)]
pub struct AccessClaims {
    /// Session.
    pub session_id: Uuid,
    /// Utilisateur.
    pub user_id: Uuid,
    /// Expiration.
    pub exp_ms: i64,
}

const ACCESS_PREFIX: &str = "ea1";

/// Fabrique un jeton d'accès opaque pour le client (signé HMAC, vérifiable sans base).
pub fn make_access_token(secret: &[u8], session_id: Uuid, user_id: Uuid, exp_ms: i64) -> String {
    let mut raw = Vec::with_capacity(40);
    raw.extend_from_slice(session_id.as_bytes());
    raw.extend_from_slice(user_id.as_bytes());
    raw.extend_from_slice(&exp_ms.to_be_bytes());
    let body = b64(&raw);
    let sig = sign(secret, &format!("{ACCESS_PREFIX}.{body}"));
    format!("{ACCESS_PREFIX}.{body}.{sig}")
}

/// Vérifie la signature et la forme d'un jeton d'accès (pas l'expiration).
pub fn parse_access_token(secret: &[u8], token: &str) -> Option<AccessClaims> {
    let mut it = token.split('.');
    let (p, body, sig) = (it.next()?, it.next()?, it.next()?);
    if p != ACCESS_PREFIX || it.next().is_some() || !verify_sig(secret, &format!("{p}.{body}"), sig) {
        return None;
    }
    let raw = unb64(body)?;
    if raw.len() != 40 {
        return None;
    }
    Some(AccessClaims {
        session_id: Uuid::from_slice(&raw[..16]).ok()?,
        user_id: Uuid::from_slice(&raw[16..32]).ok()?,
        exp_ms: i64::from_be_bytes(raw[32..40].try_into().ok()?),
    })
}

/// Utilisateur authentifié d'une requête.
#[derive(Clone, Copy, Debug)]
pub struct AuthUser {
    /// Utilisateur.
    pub user_id: Uuid,
    /// Session.
    pub session_id: Uuid,
    /// Appareil de la session (ou en-tête `Dowze-Note-Device`).
    pub device_id: Option<Uuid>,
}

/// État d'une session mis en cache.
#[derive(Clone, Copy)]
pub(crate) struct CachedSession {
    pub(crate) valid: bool,
    pub(crate) device_id: Option<Uuid>,
    pub(crate) checked_at_ms: i64,
}

/// Valide un jeton d'accès (signature, expiration, session non révoquée).
pub async fn authenticate(state: &AppState, token: &str) -> ApiResult<AuthUser> {
    let claims = parse_access_token(&state.cfg.signing_secret, token).ok_or_else(ApiError::unauthenticated)?;
    let now = state.clock.now_ms();
    if claims.exp_ms < now {
        return Err(ApiError::unauthenticated());
    }
    let cached = state.sessions.get(&claims.session_id).map(|c| *c);
    let s = match cached {
        Some(c) if now - c.checked_at_ms < 10_000 => c,
        _ => {
            let row: Option<(Option<i64>, Option<Uuid>)> =
                sqlx::query_as("select revoked_at_ms, device_id from sessions where session_id = $1")
                    .bind(claims.session_id)
                    .fetch_optional(&state.db)
                    .await?;
            let c = CachedSession {
                valid: matches!(row, Some((None, _))),
                device_id: row.and_then(|r| r.1),
                checked_at_ms: now,
            };
            state.sessions.insert(claims.session_id, c);
            c
        }
    };
    if !s.valid {
        return Err(ApiError::unauthenticated());
    }
    Ok(AuthUser { user_id: claims.user_id, session_id: claims.session_id, device_id: s.device_id })
}

fn bearer(parts: &Parts) -> Option<&str> {
    parts.headers.get("authorization")?.to_str().ok()?.strip_prefix("Bearer ")
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = bearer(parts).ok_or_else(ApiError::unauthenticated)?;
        let mut u = authenticate(state, token).await?;
        if let Some(d) = parts.headers.get("dowze-note-device").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()) {
            u.device_id = Some(d);
        }
        Ok(u)
    }
}

/// Utilisateur facultatif (routes publiques qui personnalisent la réponse si connecté).
pub struct MaybeUser(pub Option<AuthUser>);

impl FromRequestParts<AppState> for MaybeUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        match bearer(parts) {
            None => Ok(MaybeUser(None)),
            Some(t) => Ok(MaybeUser(Some(authenticate(state, t).await?))),
        }
    }
}

/// Ouvre une session et émet une paire de jetons.
pub async fn issue_tokens(state: &AppState, user_id: Uuid, device_id: Option<Uuid>) -> ApiResult<Tokens> {
    let now = state.clock.now_ms();
    let session_id = new_id();
    let refresh_exp = now + state.cfg.refresh_ttl_ms;
    let mut tx = state.db.begin().await?;
    sqlx::query("insert into sessions (session_id, user_id, device_id, created_at_ms, last_used_ms, refresh_expires_at_ms) values ($1,$2,$3,$4,$4,$5)")
        .bind(session_id)
        .bind(user_id)
        .bind(device_id)
        .bind(now)
        .bind(refresh_exp)
        .execute(&mut *tx)
        .await?;
    let refresh = new_refresh(&mut tx, session_id, now).await?;
    tx.commit().await?;
    let access_exp = now + state.cfg.access_ttl_ms;
    Ok(Tokens {
        access_token: make_access_token(&state.cfg.signing_secret, session_id, user_id, access_exp),
        access_expires_at_ms: access_exp,
        refresh_token: refresh,
        refresh_expires_at_ms: refresh_exp,
    })
}

async fn new_refresh(tx: &mut Transaction<'_, Postgres>, session_id: Uuid, now: i64) -> ApiResult<String> {
    let t = format!("er1.{}", random_token());
    sqlx::query("insert into refresh_tokens (token_hash, session_id, issued_at_ms) values ($1,$2,$3)")
        .bind(hash_token(&t))
        .bind(session_id)
        .bind(now)
        .execute(&mut **tx)
        .await?;
    Ok(t)
}

/// Rafraîchit : rotation du jeton long ; la réutilisation d'un ancien jeton révoque la famille.
pub async fn refresh_tokens(state: &AppState, refresh: &str) -> ApiResult<Tokens> {
    let now = state.clock.now_ms();
    let mut tx = state.db.begin().await?;
    let row: Option<(Uuid, Option<i64>, Uuid, Option<i64>, i64)> = sqlx::query_as(
        "select r.session_id, r.used_at_ms, s.user_id, s.revoked_at_ms, s.refresh_expires_at_ms
         from refresh_tokens r join sessions s on s.session_id = r.session_id where r.token_hash = $1 for update of r",
    )
    .bind(hash_token(refresh))
    .fetch_optional(&mut *tx)
    .await?;
    let Some((session_id, used, user_id, revoked, exp)) = row else { return Err(ApiError::unauthenticated()) };
    if revoked.is_some() || exp < now {
        return Err(ApiError::unauthenticated());
    }
    if used.is_some() {
        // Réutilisation : vol probable, on révoque toute la famille.
        sqlx::query("update sessions set revoked_at_ms = $2, revoked_reason = 'refresh_reuse' where session_id = $1")
            .bind(session_id)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        state.sessions.remove(&session_id);
        return Err(ApiError::unauthenticated());
    }
    sqlx::query("update refresh_tokens set used_at_ms = $2 where token_hash = $1")
        .bind(hash_token(refresh))
        .bind(now)
        .execute(&mut *tx)
        .await?;
    let new_exp = now + state.cfg.refresh_ttl_ms;
    sqlx::query("update sessions set last_used_ms = $2, refresh_expires_at_ms = $3 where session_id = $1")
        .bind(session_id)
        .bind(now)
        .bind(new_exp)
        .execute(&mut *tx)
        .await?;
    let refresh = new_refresh(&mut tx, session_id, now).await?;
    tx.commit().await?;
    let access_exp = now + state.cfg.access_ttl_ms;
    Ok(Tokens {
        access_token: make_access_token(&state.cfg.signing_secret, session_id, user_id, access_exp),
        access_expires_at_ms: access_exp,
        refresh_token: refresh,
        refresh_expires_at_ms: new_exp,
    })
}

/// Révoque des sessions (déconnexion, appareil supprimé, compte supprimé).
pub async fn revoke_sessions(state: &AppState, filter: RevokeFilter, reason: &str) -> ApiResult<()> {
    let now = state.clock.now_ms();
    let ids: Vec<(Uuid, Uuid)> = match filter {
        RevokeFilter::Session(s) => {
            sqlx::query_as("update sessions set revoked_at_ms = $2, revoked_reason = $3 where session_id = $1 and revoked_at_ms is null returning session_id, user_id")
                .bind(s).bind(now).bind(reason).fetch_all(&state.db).await?
        }
        RevokeFilter::Device(d) => {
            sqlx::query_as("update sessions set revoked_at_ms = $2, revoked_reason = $3 where device_id = $1 and revoked_at_ms is null returning session_id, user_id")
                .bind(d).bind(now).bind(reason).fetch_all(&state.db).await?
        }
        RevokeFilter::User(u) => {
            sqlx::query_as("update sessions set revoked_at_ms = $2, revoked_reason = $3 where user_id = $1 and revoked_at_ms is null returning session_id, user_id")
                .bind(u).bind(now).bind(reason).fetch_all(&state.db).await?
        }
    };
    for (sid, uid) in ids {
        state.sessions.remove(&sid);
        state
            .bus
            .publish(crate::bus::BusEvent::User { user_id: uid, event: crate::bus::UserEvent::SessionRevoked { session_id: sid } })
            .await;
    }
    Ok(())
}

/// Portée d'une révocation.
pub enum RevokeFilter {
    /// Une session.
    Session(Uuid),
    /// Toutes les sessions d'un appareil.
    Device(Uuid),
    /// Toutes les sessions d'un utilisateur.
    User(Uuid),
}

/// Utilisateur public.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct UserRow {
    /// Identifiant.
    pub user_id: Uuid,
    /// E-mail.
    pub email: String,
    /// Nom.
    pub display_name: String,
    /// Avatar.
    pub avatar_url: Option<String>,
    /// Vérifié.
    pub email_verified: bool,
    /// Création.
    pub created_at_ms: i64,
}

/// Charge l'utilisateur public.
pub async fn load_user(db: &PgPool, user_id: Uuid) -> ApiResult<UserRow> {
    Ok(sqlx::query_as("select user_id, email, display_name, avatar_url, email_verified, created_at_ms from users where user_id = $1")
        .bind(user_id)
        .fetch_one(db)
        .await?)
}

/// Crée un compte (espace privé, invitations en attente converties).
pub async fn create_user(
    state: &AppState,
    email: &str,
    display_name: &str,
    password_hash: Option<String>,
    verified: bool,
) -> ApiResult<Uuid> {
    let now = state.clock.now_ms();
    let user_id = new_id();
    let mut tx = state.db.begin().await?;
    let inserted = sqlx::query(
        "insert into users (user_id, email, email_verified, password_hash, display_name, created_at_ms) values ($1,$2,$3,$4,$5,$6) on conflict (email) do nothing",
    )
    .bind(user_id)
    .bind(email)
    .bind(verified)
    .bind(password_hash)
    .bind(display_name)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError::conflict("conflict_retry", "compte déjà existant"));
    }
    let ws = new_id();
    sqlx::query("insert into workspaces (workspace_id, kind, name, owner_id, created_at_ms, updated_at_ms) values ($1,'private','Mes notes',$2,$3,$3)")
        .bind(ws)
        .bind(user_id)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    sqlx::query("insert into workspace_members (workspace_id, user_id, role, added_at_ms) values ($1,$2,'owner',$3)")
        .bind(ws)
        .bind(user_id)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    if state.cfg.default_plan != "free" {
        sqlx::query("insert into subscriptions (user_id, plan, source, state, updated_at_ms) values ($1,$2,'default','active',$3)")
            .bind(user_id)
            .bind(&state.cfg.default_plan)
            .bind(now)
            .execute(&mut *tx)
            .await?;
    }
    // Invitations sur des notes adressées à cet e-mail avant l'inscription.
    let invited: Vec<(Uuid,)> = sqlx::query_as(
        "insert into note_members (note_id, user_id, role, added_by, added_at_ms)
         select note_id, $1, role, invited_by, $3 from note_invites where email = $2
         on conflict do nothing returning note_id",
    )
    .bind(user_id)
    .bind(email)
    .bind(now)
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query("delete from note_invites where email = $1").bind(email).execute(&mut *tx).await?;
    sqlx::query("update org_members set user_id = $1 where email = $2 and user_id is null").bind(user_id).bind(email).execute(&mut *tx).await?;
    crate::library::touch(&mut tx, now, "workspace", ws, &[user_id]).await?;
    for (n,) in &invited {
        crate::library::touch(&mut tx, now, "note", *n, &[user_id]).await?;
    }
    tx.commit().await?;
    Ok(user_id)
}

/// Annule une suppression de compte en attente (connexion dans les 30 jours).
/// Prévient l'utilisateur par e-mail quand une suppression était effectivement en attente.
pub async fn cancel_pending_deletion(st: &AppState, user_id: Uuid) -> ApiResult<()> {
    let email: Option<String> =
        sqlx::query_scalar("update users set deletion_requested_at_ms = null where user_id = $1 and deleted_at_ms is null and deletion_requested_at_ms is not null returning email")
            .bind(user_id)
            .fetch_optional(&st.db)
            .await?;
    if let Some(e) = email {
        crate::compliance::record(st, user_id, "erasure_cancelled", "user", serde_json::json!({})).await;
        let _ = crate::mailer::send(st, &e, crate::mailer::Template::DeletionCancelled, None).await;
    }
    Ok(())
}

/// Corps `{user, tokens}`.
pub async fn login_response(state: &AppState, user_id: Uuid, device_id: Option<Uuid>) -> ApiResult<serde_json::Value> {
    let deleted: Option<i64> = sqlx::query_scalar("select deleted_at_ms from users where user_id = $1").bind(user_id).fetch_one(&state.db).await?;
    if deleted.is_some() {
        return Err(ApiError::invalid_credentials());
    }
    // Mot de passe, lien magique : refusés si l'organisation impose le SSO.
    crate::rights::orgadmin::check_login(state, user_id, &crate::rights::orgadmin::LoginMethod::Direct).await?;
    cancel_pending_deletion(state, user_id).await?;
    let user = load_user(&state.db, user_id).await?;
    let tokens = issue_tokens(state, user_id, device_id).await?;
    Ok(json!({ "user": user, "tokens": tokens }))
}

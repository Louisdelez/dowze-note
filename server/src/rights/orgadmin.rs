//! Organisations, éducation et administration (phase 6), en complément de `orgs.rs` :
//!
//! * **facturation d'organisation** : essai de 30 jours à la création, Checkout Stripe au nombre
//!   de sièges, portail, changement du nombre de sièges au prorata ;
//! * **sièges** : mode `auto` (chaque membre actif ou invité occupe un siège) ou `manual`
//!   (l'administrateur attribue) ; le plan de l'organisation ne s'applique qu'aux membres qui
//!   occupent un siège ; refus `409 seat_limit_reached` ;
//! * **licences en volume** (établissements) : octrois `license` posés par l'opérateur
//!   (`/v1/operator/*`, jeton `DOWZE_NOTE_OPERATOR_TOKEN`), sièges cumulés ; **clés de déploiement**
//!   (MDM, `LicenseKey`) activées par `POST /v1/licenses/activate` ;
//! * **SSO** : OpenID Connect seulement (pas de SAML : aucune bibliothèque SAML en Rust pur,
//!   sous licence permissive, n'offre aujourd'hui une vérification de signature XML jugée
//!   assez sûre). Modes `google`, `microsoft` (fournisseurs du compte) ou `oidc` (fournisseur
//!   propre à l'organisation : émetteur, client, secret chiffré, domaines vérifiés). Une
//!   organisation qui impose le SSO refuse les autres connexions de ses membres (sauf le
//!   propriétaire, accès de secours), et activer l'exigence déconnecte les membres.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{upsert, GrantInput, Subject};
use crate::auth::oidc::OidcProvider;
use crate::auth::routes::{AppOAuth, CallbackParams};
use crate::auth::AuthUser;
use crate::config::OidcProviderConfig;
use crate::error::{ApiError, ApiResult};
use crate::util::{decrypt, encrypt, new_id, normalize_email, random_token, JsonBody};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/orgs/{id}/billing", get(billing))
        .route("/v1/orgs/{id}/billing/checkout", post(org_checkout))
        .route("/v1/orgs/{id}/billing/portal", post(org_portal))
        .route("/v1/orgs/{id}/billing/seats", put(org_seat_count))
        .route("/v1/orgs/{id}/seats", get(seats))
        .route("/v1/orgs/{id}/seats/mode", put(seat_mode))
        .route("/v1/orgs/{id}/seats/{user_id}", put(assign_seat).delete(release_seat))
        .route("/v1/orgs/{id}/sso", get(get_sso).put(put_sso))
        .route("/v1/licenses/activate", post(activate_license))
        .route("/v1/auth/sso/start", post(sso_start))
        .route("/v1/auth/sso/callback", get(sso_callback))
        .route("/v1/operator/orgs/{id}/licenses", post(op_license))
        .route("/v1/operator/users/{id}/grants", post(op_user_grant))
        .route("/v1/operator/grants/{id}/revoke", post(op_revoke))
}

async fn role(st: &AppState, org: Uuid, user: Uuid) -> ApiResult<String> {
    sqlx::query_scalar("select m.role from org_members m join orgs o on o.org_id = m.org_id where m.org_id = $1 and m.user_id = $2 and m.state = 'active' and o.deleted_at_ms is null")
        .bind(org)
        .bind(user)
        .fetch_optional(&st.db)
        .await?
        .ok_or_else(ApiError::not_found)
}

async fn require_admin(st: &AppState, org: Uuid, user: Uuid) -> ApiResult<String> {
    let r = role(st, org, user).await?;
    if r == "member" {
        return Err(ApiError::forbidden());
    }
    Ok(r)
}

async fn require_owner(st: &AppState, org: Uuid, user: Uuid) -> ApiResult<()> {
    if role(st, org, user).await? != "owner" {
        return Err(ApiError::forbidden());
    }
    Ok(())
}

/// Essai d'organisation (à la création) : plan `team`, sièges et durée configurables.
pub async fn start_org_trial(st: &AppState, org: Uuid) -> ApiResult<()> {
    let s = &st.rights.settings;
    let now = st.clock.now_ms();
    let ends = now + s.org_trial_days * 86_400_000;
    let mut g = GrantInput::new(Subject::Org(org), "team", "trial", &format!("org-trial-{org}"), "trialing", "org:created");
    g.seats = Some(s.org_trial_seats);
    g.trial_ends_at_ms = Some(ends);
    g.expires_at_ms = Some(ends);
    g.auto_renew = false;
    upsert(st, g).await?;
    Ok(())
}

/// Sièges occupés.
pub async fn seats_used(st: &AppState, org: Uuid) -> ApiResult<i64> {
    let mode: String = sqlx::query_scalar("select seat_mode from orgs where org_id = $1").bind(org).fetch_one(&st.db).await?;
    let q = if mode == "manual" {
        "select count(*) from org_members where org_id = $1 and state in ('active','pending') and seat"
    } else {
        "select count(*) from org_members where org_id = $1 and state in ('active','pending')"
    };
    Ok(sqlx::query_scalar(q).bind(org).fetch_one(&st.db).await?)
}

/// Un siège est-il libre ?
pub async fn seat_available(st: &AppState, org: Uuid) -> ApiResult<bool> {
    let max: i32 = sqlx::query_scalar("select seats_max from orgs where org_id = $1").bind(org).fetch_one(&st.db).await?;
    Ok(seats_used(st, org).await? < i64::from(max))
}

/// Siège attribué d'office à un nouveau membre (mode `auto`) ; en mode `manual`, l'administrateur
/// attribue.
pub async fn seat_for_new_member(st: &AppState, org: Uuid) -> ApiResult<bool> {
    let mode: String = sqlx::query_scalar("select seat_mode from orgs where org_id = $1").bind(org).fetch_one(&st.db).await?;
    Ok(mode == "auto")
}

async fn billing(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let now = st.clock.now_ms();
    let o: (String, String, i32, Option<i64>, Option<i64>, String) =
        sqlx::query_as("select plan, billing_state, seats_max, trial_ends_at_ms, plan_expires_at_ms, seat_mode from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    let grants: Vec<Value> = super::grants_of(&st, Subject::Org(id)).await?.iter().map(|g| g.to_json(now)).collect();
    Ok(Json(json!({
        "plan": o.0, "billing_state": o.1, "seats_max": o.2, "seats_used": seats_used(&st, id).await?, "trial_ends_at_ms": o.3,
        "plan_expires_at_ms": o.4, "seat_mode": o.5, "grants": grants,
    })))
}

/// Corps de `POST /v1/orgs/{id}/billing/checkout`.
#[derive(Deserialize)]
pub struct OrgCheckoutBody {
    plan: String,
    period: String,
    seats: i32,
}

async fn org_checkout(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<OrgCheckoutBody>) -> ApiResult<Json<Value>> {
    require_owner(&st, id, user.user_id).await?;
    if !(1..=100_000).contains(&b.seats) {
        return Err(ApiError::invalid("seats"));
    }
    if i64::from(b.seats) < seats_used(&st, id).await? {
        return Err(ApiError::conflict("seats_in_use", "moins de sièges que de membres"));
    }
    let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let url = super::stripe::checkout(&st, Subject::Org(id), &email, &b.plan, &b.period, Some(b.seats)).await?;
    Ok(Json(json!({ "checkout_url": url })))
}

/// Corps de `POST /v1/orgs/{id}/billing/portal`.
#[derive(Deserialize)]
pub struct PortalBody {
    action: Option<String>,
}

async fn org_portal(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<PortalBody>) -> ApiResult<Json<Value>> {
    require_owner(&st, id, user.user_id).await?;
    let url = super::stripe::portal(&st, Subject::Org(id), b.action.as_deref().unwrap_or("change_plan")).await?;
    Ok(Json(json!({ "portal_url": url })))
}

/// Corps de `PUT /v1/orgs/{id}/billing/seats`.
#[derive(Deserialize)]
pub struct SeatCountBody {
    seats: i32,
}

async fn org_seat_count(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<SeatCountBody>) -> ApiResult<Json<Value>> {
    require_owner(&st, id, user.user_id).await?;
    if b.seats < 1 || i64::from(b.seats) < seats_used(&st, id).await? {
        return Err(ApiError::conflict("seats_in_use", "moins de sièges que de membres"));
    }
    super::stripe::set_quantity(&st, id, b.seats).await?;
    crate::orgs::audit_event(&st, id, "billing.seats_changed", Some(user.user_id), "org", &id.to_string(), json!({ "seats": b.seats })).await;
    billing(State(st), user, Path(id)).await
}

async fn seats(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let (max, mode): (i32, String) = sqlx::query_as("select seats_max, seat_mode from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    let members: Vec<Value> = sqlx::query_scalar(
        "select jsonb_build_object('user_id', user_id, 'email', email, 'role', role, 'state', state, 'seat', seat) from org_members where org_id = $1 and state in ('active','pending') order by email",
    )
    .bind(id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "mode": mode, "seats_max": max, "seats_used": seats_used(&st, id).await?, "members": members })))
}

/// Corps de `PUT /v1/orgs/{id}/seats/mode`.
#[derive(Deserialize)]
pub struct ModeBody {
    mode: String,
}

async fn seat_mode(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<ModeBody>) -> ApiResult<StatusCode> {
    require_owner(&st, id, user.user_id).await?;
    if !matches!(b.mode.as_str(), "auto" | "manual") {
        return Err(ApiError::invalid("mode ∈ auto|manual"));
    }
    sqlx::query("update orgs set seat_mode = $2 where org_id = $1").bind(id).bind(&b.mode).execute(&st.db).await?;
    if b.mode == "auto" {
        sqlx::query("update org_members set seat = true where org_id = $1").bind(id).execute(&st.db).await?;
    }
    crate::orgs::audit_event(&st, id, "seats.mode_changed", Some(user.user_id), "org", &id.to_string(), json!({ "mode": b.mode })).await;
    notify_members(&st, id).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn notify_members(st: &AppState, org: Uuid) {
    let members: Vec<Uuid> = sqlx::query_scalar("select user_id from org_members where org_id = $1 and state = 'active' and user_id is not null").bind(org).fetch_all(&st.db).await.unwrap_or_default();
    for m in members {
        crate::entitlements::notify_changed(st, m).await;
    }
}

async fn assign_seat(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    require_admin(&st, id, user.user_id).await?;
    let mut tx = st.db.begin().await?;
    // Verrou de l'organisation : deux attributions simultanées ne dépassent pas le plafond.
    let (max, mode): (i32, String) = sqlx::query_as("select seats_max, seat_mode from orgs where org_id = $1 for update").bind(id).fetch_one(&mut *tx).await?;
    if mode != "manual" {
        return Err(ApiError::conflict("seat_mode_auto", "sièges attribués automatiquement"));
    }
    let has: Option<bool> = sqlx::query_scalar("select seat from org_members where org_id = $1 and user_id = $2 and state in ('active','pending')").bind(id).bind(uid).fetch_optional(&mut *tx).await?;
    match has {
        None => return Err(ApiError::not_found()),
        Some(true) => return Ok(StatusCode::NO_CONTENT),
        Some(false) => {}
    }
    let used: i64 = sqlx::query_scalar("select count(*) from org_members where org_id = $1 and state in ('active','pending') and seat").bind(id).fetch_one(&mut *tx).await?;
    if used >= i64::from(max) {
        return Err(ApiError::conflict("seat_limit_reached", "tous les sièges sont attribués").with_details(json!({ "seats_max": max })));
    }
    sqlx::query("update org_members set seat = true where org_id = $1 and user_id = $2").bind(id).bind(uid).execute(&mut *tx).await?;
    tx.commit().await?;
    crate::orgs::audit_event(&st, id, "seat.assigned", Some(user.user_id), "user", &uid.to_string(), json!({})).await;
    crate::entitlements::notify_changed(&st, uid).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn release_seat(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    require_admin(&st, id, user.user_id).await?;
    let mode: String = sqlx::query_scalar("select seat_mode from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    if mode != "manual" {
        return Err(ApiError::conflict("seat_mode_auto", "sièges attribués automatiquement"));
    }
    sqlx::query("update org_members set seat = false where org_id = $1 and user_id = $2 and role <> 'owner'").bind(id).bind(uid).execute(&st.db).await?;
    crate::orgs::audit_event(&st, id, "seat.released", Some(user.user_id), "user", &uid.to_string(), json!({})).await;
    crate::entitlements::notify_changed(&st, uid).await;
    Ok(StatusCode::NO_CONTENT)
}

// ------------------------------------------------------------------------------- licences

/// Corps de `POST /v1/licenses/activate`.
#[derive(Deserialize)]
pub struct ActivateBody {
    license_key: String,
    device_id: Option<Uuid>,
}

/// Activation d'une clé de déploiement (MDM `LicenseKey`) : l'utilisateur rejoint
/// l'organisation avec un siège. Refus `seat_limit_reached` si la clé ou l'organisation est
/// pleine, `in_other_org` s'il appartient déjà à une autre organisation.
async fn activate_license(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ActivateBody>) -> ApiResult<Json<Value>> {
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    let lic: Option<(Uuid, Uuid, i32, i32, Option<i64>, Option<i64>)> = sqlx::query_as(
        "select license_id, org_id, seats, activations, expires_at_ms, revoked_at_ms from org_licenses where license_key = $1 for update",
    )
    .bind(b.license_key.trim())
    .fetch_optional(&mut *tx)
    .await?;
    let Some((lid, org, seats, activations, expires, revoked)) = lic else { return Err(ApiError::new(StatusCode::NOT_FOUND, "invalid_license", "clé de licence inconnue")) };
    if revoked.is_some() || expires.is_some_and(|e| e <= now) {
        return Err(ApiError::new(StatusCode::FORBIDDEN, "license_expired", "clé de licence expirée ou révoquée"));
    }
    let already: bool = sqlx::query_scalar("select exists(select 1 from license_activations where license_id = $1 and user_id = $2)").bind(lid).bind(user.user_id).fetch_one(&mut *tx).await?;
    let other: bool = sqlx::query_scalar("select exists(select 1 from org_members where user_id = $1 and state = 'active' and org_id <> $2)").bind(user.user_id).bind(org).fetch_one(&mut *tx).await?;
    if other {
        return Err(ApiError::conflict("in_other_org", "déjà membre d'une autre organisation"));
    }
    if !already {
        if activations >= seats {
            return Err(ApiError::conflict("seat_limit_reached", "toutes les activations de la clé sont utilisées"));
        }
        let (max,): (i32,) = sqlx::query_as("select seats_max from orgs where org_id = $1 for update").bind(org).fetch_one(&mut *tx).await?;
        let member_has_seat: bool = sqlx::query_scalar("select exists(select 1 from org_members where org_id = $1 and user_id = $2 and state = 'active' and seat)").bind(org).bind(user.user_id).fetch_one(&mut *tx).await?;
        let used: i64 = sqlx::query_scalar("select count(*) from org_members where org_id = $1 and state in ('active','pending') and seat").bind(org).fetch_one(&mut *tx).await?;
        if !member_has_seat && used >= i64::from(max) {
            return Err(ApiError::conflict("seat_limit_reached", "tous les sièges de l'organisation sont utilisés"));
        }
        sqlx::query("insert into license_activations (license_id, user_id, device_id, at_ms) values ($1,$2,$3,$4)").bind(lid).bind(user.user_id).bind(b.device_id).bind(now).execute(&mut *tx).await?;
        sqlx::query("update org_licenses set activations = activations + 1 where license_id = $1").bind(lid).execute(&mut *tx).await?;
        let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user.user_id).fetch_one(&mut *tx).await?;
        sqlx::query(
            "insert into org_members (org_id, email, user_id, role, state, invited_at_ms, joined_at_ms, seat) values ($1,$2,$3,'member','active',$4,$4,true)
             on conflict (org_id, email) do update set user_id = $3, state = 'active', seat = true, joined_at_ms = coalesce(org_members.joined_at_ms, $4)",
        )
        .bind(org)
        .bind(email)
        .bind(user.user_id)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    crate::orgs::audit_event(&st, org, "license.activated", Some(user.user_id), "license", &lid.to_string(), json!({ "device_id": b.device_id })).await;
    crate::compliance::mark_managed(&st, user.user_id, org, "license").await;
    crate::entitlements::notify_changed(&st, user.user_id).await;
    Ok(Json(json!({ "org_id": org, "entitlements": crate::entitlements::to_json(&st, user.user_id).await? })))
}

// ------------------------------------------------------------------------------- SSO

/// Réglage SSO d'une organisation.
#[derive(Deserialize)]
pub struct SsoBody {
    /// `none`, `google`, `microsoft`, `oidc`.
    mode: String,
    issuer: Option<String>,
    client_id: Option<String>,
    client_secret: Option<String>,
    /// Domaines de messagerie couverts (doivent être vérifiés).
    #[serde(default)]
    domains: Vec<String>,
}

async fn get_sso(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let mut v: Value = sqlx::query_scalar("select sso from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    if let Some(o) = v.as_object_mut() {
        let has_secret = o.remove("client_secret_enc").is_some();
        o.insert("has_client_secret".into(), json!(has_secret));
    }
    if v.get("mode").is_none() {
        v = json!({ "mode": "none", "domains": [], "has_client_secret": false });
    }
    Ok(Json(v))
}

async fn put_sso(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<SsoBody>) -> ApiResult<Json<Value>> {
    require_owner(&st, id, user.user_id).await?;
    if !matches!(b.mode.as_str(), "none" | "google" | "microsoft" | "oidc") {
        return Err(ApiError::invalid("mode ∈ none|google|microsoft|oidc"));
    }
    let mut domains = Vec::new();
    for d in &b.domains {
        let d = d.trim().to_lowercase();
        let ok: bool = sqlx::query_scalar("select exists(select 1 from org_domains where org_id = $1 and domain = $2 and verified_at_ms is not null)").bind(id).bind(&d).fetch_one(&st.db).await?;
        if !ok {
            return Err(ApiError::unprocessable("domain_not_verified", format!("domaine non vérifié : {d}")));
        }
        domains.push(d);
    }
    let mut v = json!({ "mode": b.mode, "domains": domains });
    if b.mode == "oidc" {
        let (Some(issuer), Some(client_id)) = (&b.issuer, &b.client_id) else { return Err(ApiError::invalid("issuer et client_id requis")) };
        if !issuer.starts_with("https://") && !issuer.starts_with("http://127.0.0.1") && !issuer.starts_with("http://localhost") {
            return Err(ApiError::invalid("issuer https requis"));
        }
        if domains.is_empty() {
            return Err(ApiError::invalid("au moins un domaine vérifié"));
        }
        v["issuer"] = json!(issuer);
        v["client_id"] = json!(client_id);
        let old: Value = sqlx::query_scalar("select sso from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
        v["client_secret_enc"] = match &b.client_secret {
            Some(s) => json!(hex::encode(encrypt(&st.cfg.data_key, s.as_bytes()))),
            None => old["client_secret_enc"].clone(),
        };
    }
    sqlx::query("update orgs set sso = $2, controls = controls || jsonb_build_object('sso_required', $3::text) where org_id = $1").bind(id).bind(&v).bind(&b.mode).execute(&st.db).await?;
    crate::orgs::audit_event(&st, id, "sso.updated", Some(user.user_id), "org", &id.to_string(), json!({ "mode": b.mode, "domains": v["domains"] })).await;
    if b.mode != "none" {
        // Tous les membres (sauf l'auteur) se reconnectent avec le SSO.
        let members: Vec<Uuid> = sqlx::query_scalar("select user_id from org_members where org_id = $1 and state = 'active' and user_id is not null and user_id <> $2").bind(id).bind(user.user_id).fetch_all(&st.db).await?;
        for m in members {
            crate::auth::revoke_sessions(&st, crate::auth::RevokeFilter::User(m), "sso_required").await?;
        }
    }
    get_sso(State(st), user, Path(id)).await
}

/// Méthode de connexion (contrôle du SSO imposé).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginMethod {
    /// Mot de passe, lien magique, inscription.
    Direct,
    /// Fournisseur fédéré du compte (`google`, `microsoft`, `apple`…).
    Federated(String),
    /// SSO OIDC de l'organisation.
    OrgSso(Uuid),
}

/// Refuse une connexion qui contourne le SSO imposé par l'organisation de l'utilisateur
/// (`403 sso_required {org_id, mode}`). Le propriétaire garde un accès de secours.
pub async fn check_login(st: &AppState, user: Uuid, method: &LoginMethod) -> ApiResult<()> {
    let row: Option<(Uuid, String, Value)> = sqlx::query_as(
        "select o.org_id, m.role, o.sso from org_members m join orgs o on o.org_id = m.org_id where m.user_id = $1 and m.state = 'active' and o.deleted_at_ms is null limit 1",
    )
    .bind(user)
    .fetch_optional(&st.db)
    .await?;
    let Some((org, role, sso)) = row else { return Ok(()) };
    let mode = sso["mode"].as_str().unwrap_or("none");
    if mode == "none" || role == "owner" {
        return Ok(());
    }
    let ok = match method {
        LoginMethod::OrgSso(o) => *o == org,
        LoginMethod::Federated(p) => p == mode,
        LoginMethod::Direct => false,
    };
    if ok {
        Ok(())
    } else {
        Err(ApiError::new(StatusCode::FORBIDDEN, "sso_required", "votre organisation impose la connexion unique").with_details(json!({ "org_id": org, "mode": mode })))
    }
}

fn org_provider(st: &AppState, org: Uuid, sso: &Value) -> ApiResult<OidcProvider> {
    let secret = sso["client_secret_enc"].as_str().and_then(|h| hex::decode(h).ok()).and_then(|b| decrypt(&st.cfg.data_key, &b)).map(|b| String::from_utf8_lossy(&b).into_owned());
    Ok(OidcProvider::new(
        OidcProviderConfig {
            name: format!("org:{org}"),
            issuer: sso["issuer"].as_str().ok_or_else(|| ApiError::invalid("SSO OIDC non configuré"))?.into(),
            client_id: sso["client_id"].as_str().unwrap_or("").into(),
            client_secret: secret,
            scopes: "openid email profile".into(),
            apple_team_id: None,
            apple_key_id: None,
            apple_private_key: None,
            multi_tenant: false,
            native_client_ids: Vec::new(),
        },
        st.http.clone(),
    ))
}

fn sso_callback_url(st: &AppState) -> String {
    format!("{}/v1/auth/sso/callback", st.cfg.public_url.trim_end_matches('/'))
}

/// Corps de `POST /v1/auth/sso/start`.
#[derive(Deserialize)]
pub struct SsoStartBody {
    email: String,
    #[serde(flatten)]
    app: AppOAuthBody,
}

/// Paramètres OAuth de l'application (comme `/v1/auth/federated/{provider}/start`).
#[derive(Deserialize, Default)]
pub struct AppOAuthBody {
    client_id: Option<String>,
    redirect_uri: Option<String>,
    code_challenge: Option<String>,
    state: Option<String>,
}

/// `POST /v1/auth/sso/start {email, client_id?, redirect_uri?, code_challenge?, state?}` →
/// `{mode, authorize_url?}` : découverte de l'organisation par le domaine vérifié de l'adresse.
/// `mode` `google` / `microsoft` : l'app passe par la connexion fédérée habituelle.
async fn sso_start(State(st): State<AppState>, JsonBody(b): JsonBody<SsoStartBody>) -> ApiResult<Json<Value>> {
    let email = normalize_email(&b.email).ok_or_else(|| ApiError::invalid("adresse invalide"))?;
    let domain = email.split('@').nth(1).unwrap_or("").to_string();
    let row: Option<(Uuid, Value)> = sqlx::query_as(
        "select o.org_id, o.sso from orgs o join org_domains d on d.org_id = o.org_id where d.domain = $1 and d.verified_at_ms is not null and o.deleted_at_ms is null and o.sso->>'mode' is not null limit 1",
    )
    .bind(&domain)
    .fetch_optional(&st.db)
    .await?;
    let Some((org, sso)) = row else { return Ok(Json(json!({ "mode": "none" }))) };
    let mode = sso["mode"].as_str().unwrap_or("none").to_string();
    if mode != "oidc" {
        return Ok(Json(json!({ "mode": mode, "org_id": org })));
    }
    let p = org_provider(&st, org, &sso)?;
    let (state, nonce, verifier) = (random_token(), random_token(), random_token());
    sqlx::query(
        "insert into oauth_states (state, purpose, provider, nonce, pkce_verifier, client_id, redirect_uri, code_challenge, app_state, return_to, user_id, expires_at_ms)
         values ($1,'org_sso',$2,$3,$4,$5,$6,$7,$8,$9,null,$10)",
    )
    .bind(&state)
    .bind(format!("org:{org}"))
    .bind(&nonce)
    .bind(&verifier)
    .bind(&b.app.client_id)
    .bind(&b.app.redirect_uri)
    .bind(&b.app.code_challenge)
    .bind(&b.app.state)
    .bind(&email)
    .bind(st.clock.now_ms() + 600_000)
    .execute(&st.db)
    .await?;
    let url = p.authorize_url(&sso_callback_url(&st), &state, &nonce, &verifier, None).await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    Ok(Json(json!({ "mode": "oidc", "org_id": org, "authorize_url": url })))
}

/// `GET /v1/auth/sso/callback` : jeton d'identité vérifié (signature, émetteur, audience,
/// nonce, PKCE), adresse dans un domaine vérifié de l'organisation, compte créé ou retrouvé,
/// puis code d'autorisation vers l'application (comme la connexion fédérée).
async fn sso_callback(State(st): State<AppState>, Query(p): Query<CallbackParams>, _h: HeaderMap) -> ApiResult<Response> {
    if let Some(e) = p.error {
        return Err(ApiError::invalid(format!("fournisseur : {e}")));
    }
    type Row = (String, String, String, Option<String>, Option<String>, Option<String>, Option<String>);
    let row: Option<Row> = sqlx::query_as(
        "delete from oauth_states where state = $1 and purpose = 'org_sso' and expires_at_ms > $2 returning provider, nonce, pkce_verifier, client_id, redirect_uri, code_challenge, app_state",
    )
    .bind(&p.state)
    .bind(st.clock.now_ms())
    .fetch_optional(&st.db)
    .await?;
    let Some((prov, nonce, verifier, client_id, redirect_uri, code_challenge, app_state)) = row else { return Err(ApiError::invalid("état inconnu ou expiré")) };
    let org: Uuid = prov.strip_prefix("org:").and_then(|s| s.parse().ok()).ok_or_else(|| ApiError::invalid("état incohérent"))?;
    let sso: Value = sqlx::query_scalar("select sso from orgs where org_id = $1").bind(org).fetch_one(&st.db).await?;
    let provider = org_provider(&st, org, &sso)?;
    let code = p.code.ok_or_else(|| ApiError::invalid("code absent"))?;
    let id = provider
        .exchange(&code, &sso_callback_url(&st), &verifier, &nonce, st.clock.now_ms() / 1000)
        .await
        .map_err(|e| ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials", e.to_string()))?;
    let email = id.email.as_deref().and_then(normalize_email).ok_or_else(|| ApiError::invalid("adresse absente du jeton d'identité"))?;
    let domain = email.split('@').nth(1).unwrap_or("");
    if !sso["domains"].as_array().is_some_and(|d| d.iter().any(|x| x.as_str() == Some(domain))) {
        return Err(ApiError::new(StatusCode::FORBIDDEN, "forbidden", "domaine hors de l'organisation"));
    }
    let existing: Option<Uuid> = sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(&email).fetch_optional(&st.db).await?;
    let user = match existing {
        Some(u) => u,
        None => crate::auth::create_user(&st, &email, id.name.as_deref().unwrap_or(""), None, true).await?,
    };
    sqlx::query("insert into federated_identities (provider, subject, user_id, email, created_at_ms) values ($1,$2,$3,$4,$5) on conflict do nothing")
        .bind(&prov)
        .bind(&id.subject)
        .bind(user)
        .bind(&email)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    // Membre de l'organisation (provisionnement juste-à-temps, siège selon le mode).
    let other: bool = sqlx::query_scalar("select exists(select 1 from org_members where user_id = $1 and state = 'active' and org_id <> $2)").bind(user).bind(org).fetch_one(&st.db).await?;
    if !other {
        let seat = seat_for_new_member(&st, org).await? && seat_available(&st, org).await?;
        let now = st.clock.now_ms();
        sqlx::query(
            "insert into org_members (org_id, email, user_id, role, state, invited_at_ms, joined_at_ms, seat) values ($1,$2,$3,'member','active',$4,$4,$5)
             on conflict (org_id, email) do update set user_id = $3, state = case when org_members.state = 'left' then 'active' else org_members.state end",
        )
        .bind(org)
        .bind(&email)
        .bind(user)
        .bind(now)
        .bind(seat)
        .execute(&st.db)
        .await?;
    }
    check_login(&st, user, &LoginMethod::OrgSso(org)).await?;
    crate::compliance::mark_managed(&st, user, org, "sso").await;
    crate::orgs::audit_event(&st, org, "sso.login", Some(user), "user", &user.to_string(), json!({})).await;
    let app = AppOAuth { client_id, redirect_uri, code_challenge, state: app_state };
    crate::auth::routes::finish_browser_login(&st, user, &app).await
}

// ------------------------------------------------------------------------------- opérateur

fn require_operator(st: &AppState, headers: &HeaderMap) -> ApiResult<()> {
    let expected = st.rights.settings.operator_token.as_deref().ok_or_else(ApiError::not_found)?;
    let got = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    if super::google_token_eq(expected, got) {
        Ok(())
    } else {
        Err(ApiError::new(StatusCode::UNAUTHORIZED, "unauthenticated", "jeton d'opérateur invalide"))
    }
}

/// Corps de `POST /v1/operator/orgs/{id}/licenses`.
#[derive(Deserialize)]
pub struct OpLicenseBody {
    plan: String,
    seats: i32,
    expires_at_ms: Option<i64>,
    /// Référence (bon de commande) : idempotence.
    reference: Option<String>,
}

/// Licence en volume (établissement, contrat) : octroi `license` de l'organisation.
async fn op_license(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(b): Json<OpLicenseBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_operator(&st, &headers)?;
    if !(1..=1_000_000).contains(&b.seats) {
        return Err(ApiError::invalid("seats"));
    }
    let reference = b.reference.unwrap_or_else(|| new_id().to_string());
    let mut g = GrantInput::new(Subject::Org(id), &b.plan, "license", &reference, "active", "operator:license");
    g.seats = Some(b.seats);
    g.expires_at_ms = b.expires_at_ms;
    g.auto_renew = false;
    g.period = Some("contract".into());
    let r = upsert(&st, g).await?;
    crate::orgs::audit_event(&st, id, "license.granted", None, "grant", &r.grant_id().to_string(), json!({ "plan": b.plan, "seats": b.seats })).await;
    Ok((StatusCode::CREATED, Json(json!({ "grant_id": r.grant_id() }))))
}

/// Corps de `POST /v1/operator/users/{id}/grants`.
#[derive(Deserialize)]
pub struct OpUserGrantBody {
    plan: String,
    days: Option<i64>,
    reference: Option<String>,
}

async fn op_user_grant(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(b): Json<OpUserGrantBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_operator(&st, &headers)?;
    let reference = b.reference.unwrap_or_else(|| new_id().to_string());
    let mut g = GrantInput::new(Subject::User(id), &b.plan, "operator", &reference, "active", "operator:grant");
    g.expires_at_ms = b.days.map(|d| st.clock.now_ms() + d * 86_400_000);
    g.auto_renew = false;
    let r = upsert(&st, g).await?;
    Ok((StatusCode::CREATED, Json(json!({ "grant_id": r.grant_id() }))))
}

async fn op_revoke(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    require_operator(&st, &headers)?;
    let g: Option<(String, String)> = sqlx::query_as("select source, external_id from entitlement_grants where grant_id = $1").bind(id).fetch_optional(&st.db).await?;
    let (source, ext) = g.ok_or_else(ApiError::not_found)?;
    super::transition(&st, &source, &ext, "revoked", "operator:revoke", 0, |x| x.auto_renew = false).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Résumé lisible d'un JSON (journaux).
#[allow(dead_code)]
fn summary(v: &Value) -> String {
    v.to_string().chars().take(200).collect()
}

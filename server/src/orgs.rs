//! Organisations et administration (§18) : membres et rôles, sièges, contrôles appliqués côté
//! serveur, domaines vérifiés, demandes d'adhésion, journal d'audit et export CSV, modèles et
//! licences.

use std::io::Write;

use async_trait::async_trait;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::jobs::Job;
use crate::util::{new_id, normalize_email, random_code, random_token, JsonBody};
use crate::AppState;

/// Vérification DNS des domaines.
#[async_trait]
pub trait DnsVerifier: Send + Sync + 'static {
    /// Vrai si un enregistrement TXT du domaine contient `token`.
    async fn has_txt(&self, domain: &str, token: &str) -> bool;
}

/// Vérificateur sans résolveur (refuse) ; un résolveur réel se branche via ce trait.
pub struct NoDns;

#[async_trait]
impl DnsVerifier for NoDns {
    async fn has_txt(&self, _domain: &str, _token: &str) -> bool {
        false
    }
}

/// Vérificateur de test : accepte tout.
pub struct AcceptAllDns;

#[async_trait]
impl DnsVerifier for AcceptAllDns {
    async fn has_txt(&self, _domain: &str, _token: &str) -> bool {
        true
    }
}

const DISPOSABLE: &[&str] = &["mailinator.com", "yopmail.com", "guerrillamail.com", "10minutemail.com", "trashmail.com", "tempmail.com"];

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/orgs", post(create))
        .route("/v1/orgs/{id}", get(get_org).patch(update).delete(remove))
        .route("/v1/orgs/{id}/members", get(members).post(invite))
        .route("/v1/orgs/{id}/members/{user_id}", patch(patch_member).delete(remove_member))
        .route("/v1/orgs/{id}/members/{user_id}/resend", post(resend))
        .route("/v1/orgs/{id}/stats", get(stats))
        .route("/v1/orgs/{id}/controls", get(get_controls).put(put_controls))
        .route("/v1/orgs/{id}/domains", get(domains).post(add_domain))
        .route("/v1/orgs/{id}/domains/{domain}/verify", post(verify_domain))
        .route("/v1/orgs/{id}/join-requests", get(join_requests).post(request_join))
        .route("/v1/orgs/{id}/join-requests/{rid}/approve", post(approve_join))
        .route("/v1/orgs/{id}/join-requests/{rid}/deny", post(deny_join))
        .route("/v1/orgs/{id}/audit", get(audit))
        .route("/v1/orgs/{id}/audit/export", post(audit_export))
        .route("/v1/orgs/{id}/templates", get(templates).post(add_template))
        .route("/v1/orgs/{id}/templates/{tid}", axum::routing::delete(delete_template))
        .route("/v1/orgs/{id}/licenses", get(licenses).post(add_license))
}

/// Écrit un événement d'audit.
pub async fn audit_event(st: &AppState, org: Uuid, ty: &str, actor: Option<Uuid>, target_type: &str, target_id: &str, metadata: Value) {
    let _ = sqlx::query("insert into audit_events (org_id, type, actor_id, target_type, target_id, metadata, at_ms) values ($1,$2,$3,$4,$5,$6,$7)")
        .bind(org)
        .bind(ty)
        .bind(actor)
        .bind(target_type)
        .bind(target_id)
        .bind(metadata)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await;
}

async fn org_role(st: &AppState, org: Uuid, user: Uuid) -> ApiResult<String> {
    let r: Option<String> = sqlx::query_scalar(
        "select m.role from org_members m join orgs o on o.org_id = m.org_id where m.org_id = $1 and m.user_id = $2 and m.state = 'active' and o.deleted_at_ms is null",
    )
    .bind(org)
    .bind(user)
    .fetch_optional(&st.db)
    .await?;
    r.ok_or_else(ApiError::not_found)
}

async fn require_admin(st: &AppState, org: Uuid, user: Uuid) -> ApiResult<String> {
    let r = org_role(st, org, user).await?;
    if r == "member" {
        return Err(ApiError::forbidden());
    }
    Ok(r)
}

#[derive(Deserialize)]
struct CreateBody {
    name: String,
    industry: Option<String>,
}

async fn create(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<CreateBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    let in_org: bool = sqlx::query_scalar("select exists(select 1 from org_members where user_id = $1 and state = 'active')").bind(user.user_id).fetch_one(&st.db).await?;
    if in_org {
        return Err(ApiError::conflict("conflict_retry", "déjà membre d'une organisation"));
    }
    let id = new_id();
    let now = st.clock.now_ms();
    let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let mut tx = st.db.begin().await?;
    sqlx::query("insert into orgs (org_id, name, industry, owner_id, created_at_ms) values ($1,$2,$3,$4,$5)").bind(id).bind(&b.name).bind(&b.industry).bind(user.user_id).bind(now).execute(&mut *tx).await?;
    sqlx::query("insert into org_members (org_id, email, user_id, role, state, invited_at_ms, joined_at_ms) values ($1,$2,$3,'owner','active',$4,$4)")
        .bind(id).bind(email).bind(user.user_id).bind(now).execute(&mut *tx).await?;
    tx.commit().await?;
    // Essai de l'organisation (phase 6) : 30 jours, puis abonnement ou licence.
    crate::rights::orgadmin::start_org_trial(&st, id).await?;
    audit_event(&st, id, "org.created", Some(user.user_id), "org", &id.to_string(), json!({ "name": b.name })).await;
    crate::entitlements::notify_changed(&st, user.user_id).await;
    Ok((StatusCode::CREATED, Json(json!({ "org_id": id }))))
}

async fn get_org(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let role = org_role(&st, id, user.user_id).await?;
    let o: Value = sqlx::query_scalar("select to_jsonb(o) from orgs o where org_id = $1").bind(id).fetch_one(&st.db).await?;
    Ok(Json(json!({ "org": o, "my_role": role })))
}

#[derive(Deserialize)]
struct UpdateBody {
    name: Option<String>,
    industry: Option<String>,
}

async fn update(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<UpdateBody>) -> ApiResult<StatusCode> {
    require_admin(&st, id, user.user_id).await?;
    sqlx::query("update orgs set name = coalesce($2, name), industry = coalesce($3, industry) where org_id = $1").bind(id).bind(b.name).bind(b.industry).execute(&st.db).await?;
    audit_event(&st, id, "org.updated", Some(user.user_id), "org", &id.to_string(), json!({})).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    if org_role(&st, id, user.user_id).await? != "owner" {
        return Err(ApiError::forbidden());
    }
    sqlx::query("update orgs set deleted_at_ms = $2 where org_id = $1").bind(id).bind(st.clock.now_ms()).execute(&st.db).await?;
    audit_event(&st, id, "org.deleted", Some(user.user_id), "org", &id.to_string(), json!({})).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn members(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let rows: Vec<Value> = sqlx::query_scalar("select to_jsonb(m) - 'org_id' from org_members m where org_id = $1 order by invited_at_ms").bind(id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows })))
}

#[derive(Deserialize)]
struct InviteBody {
    emails: Vec<String>,
    #[serde(default = "member")]
    role: String,
}

fn member() -> String {
    "member".into()
}

async fn invite(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<InviteBody>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    if !matches!(b.role.as_str(), "admin" | "member") {
        return Err(ApiError::invalid("role ∈ admin|member"));
    }
    let (seats_max, name, seat_mode): (i32, String, String) = sqlx::query_as("select seats_max, name, seat_mode from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    // Mode manuel : l'invitation ne prend pas de siège (l'administrateur l'attribue ensuite).
    let auto = seat_mode == "auto";
    let mut used: i64 = if auto { sqlx::query_scalar("select count(*) from org_members where org_id = $1 and state in ('active','pending')").bind(id).fetch_one(&st.db).await? } else { 0 };
    let now = st.clock.now_ms();
    let mut invited = Vec::new();
    let mut failed = Vec::new();
    for e in b.emails {
        let Some(email) = normalize_email(&e) else {
            failed.push(json!({ "email": e, "reason": "invalid_email" }));
            continue;
        };
        if DISPOSABLE.iter().any(|d| email.ends_with(&format!("@{d}"))) {
            failed.push(json!({ "email": email, "reason": "disposable_email" }));
            continue;
        }
        let existing: Option<(String, String)> = sqlx::query_as("select role, state from org_members where org_id = $1 and email = $2").bind(id).bind(&email).fetch_optional(&st.db).await?;
        match existing {
            Some((r, _)) if r == "owner" => {
                failed.push(json!({ "email": email, "reason": "is_owner" }));
                continue;
            }
            Some(_) => {
                failed.push(json!({ "email": email, "reason": "already_invited" }));
                continue;
            }
            None => {}
        }
        let uid: Option<Uuid> = sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(&email).fetch_optional(&st.db).await?;
        if let Some(u) = uid {
            let other: bool = sqlx::query_scalar("select exists(select 1 from org_members where user_id = $1 and state = 'active' and org_id <> $2)").bind(u).bind(id).fetch_one(&st.db).await?;
            if other {
                failed.push(json!({ "email": email, "reason": "in_other_org" }));
                continue;
            }
        }
        if auto && used >= i64::from(seats_max) {
            failed.push(json!({ "email": email, "reason": "seats_exhausted" }));
            continue;
        }
        sqlx::query("insert into org_members (org_id, email, user_id, role, state, invited_at_ms, seat) values ($1,$2,$3,$4,'pending',$5,$6)")
            .bind(id).bind(&email).bind(uid).bind(&b.role).bind(now).bind(auto).execute(&st.db).await?;
        used += 1;
        let inviter_locale = crate::mailer::user_locale(&st, user.user_id).await;
        let _ = crate::mailer::send(&st, &email, crate::mailer::Template::OrgInvite { org: name.clone(), link: format!("dowze-note://orgs/{id}/join") }, inviter_locale.as_deref()).await;
        audit_event(&st, id, "member.invited", Some(user.user_id), "email", &email, json!({ "role": b.role })).await;
        invited.push(email);
    }
    Ok(Json(json!({ "invited": invited, "failed": failed })))
}

#[derive(Deserialize)]
struct MemberPatch {
    role: Option<String>,
    action: Option<String>,
}

async fn patch_member(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>, JsonBody(b): JsonBody<MemberPatch>) -> ApiResult<StatusCode> {
    // Un membre invité accepte son invitation lui-même (`action: accept`).
    if b.action.as_deref() == Some("accept") && uid == user.user_id {
        let other: bool = sqlx::query_scalar("select exists(select 1 from org_members where user_id = $1 and state = 'active' and org_id <> $2)").bind(uid).bind(id).fetch_one(&st.db).await?;
        if other {
            return Err(ApiError::conflict("conflict_retry", "déjà dans une autre organisation"));
        }
        let r = sqlx::query("update org_members set state = 'active', joined_at_ms = $3 where org_id = $1 and user_id = $2 and state = 'pending'").bind(id).bind(uid).bind(st.clock.now_ms()).execute(&st.db).await?;
        if r.rows_affected() == 0 {
            return Err(ApiError::not_found());
        }
        audit_event(&st, id, "member.joined", Some(uid), "user", &uid.to_string(), json!({})).await;
        crate::entitlements::notify_changed(&st, uid).await;
        return Ok(StatusCode::NO_CONTENT);
    }
    let my = require_admin(&st, id, user.user_id).await?;
    if let Some(r) = &b.role {
        if !matches!(r.as_str(), "owner" | "admin" | "member") || (r == "owner" && my != "owner") {
            return Err(ApiError::forbidden());
        }
        sqlx::query("update org_members set role = $3 where org_id = $1 and user_id = $2").bind(id).bind(uid).bind(r).execute(&st.db).await?;
        audit_event(&st, id, "member.role_changed", Some(user.user_id), "user", &uid.to_string(), json!({ "role": r })).await;
    }
    match b.action.as_deref() {
        Some("deactivate") => {
            sqlx::query("update org_members set state = 'inactive' where org_id = $1 and user_id = $2 and role <> 'owner'").bind(id).bind(uid).execute(&st.db).await?;
            crate::auth::revoke_sessions(&st, crate::auth::RevokeFilter::User(uid), "org_deactivated").await?;
            audit_event(&st, id, "member.deactivated", Some(user.user_id), "user", &uid.to_string(), json!({})).await;
        }
        Some("reactivate") => {
            sqlx::query("update org_members set state = 'active' where org_id = $1 and user_id = $2 and state = 'inactive'").bind(id).bind(uid).execute(&st.db).await?;
            audit_event(&st, id, "member.reactivated", Some(user.user_id), "user", &uid.to_string(), json!({})).await;
        }
        _ => {}
    }
    crate::entitlements::notify_changed(&st, uid).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_member(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    if uid != user.user_id {
        require_admin(&st, id, user.user_id).await?;
    }
    let r = sqlx::query("update org_members set state = 'left', left_at_ms = $3 where org_id = $1 and user_id = $2 and role <> 'owner'").bind(id).bind(uid).bind(st.clock.now_ms()).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    audit_event(&st, id, "member.removed", Some(user.user_id), "user", &uid.to_string(), json!({})).await;
    crate::entitlements::notify_changed(&st, uid).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn resend(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    require_admin(&st, id, user.user_id).await?;
    let email: Option<String> = sqlx::query_scalar("select email from org_members where org_id = $1 and user_id = $2 and state = 'pending'").bind(id).bind(uid).fetch_optional(&st.db).await?;
    let email = email.ok_or_else(ApiError::not_found)?;
    let org: String = sqlx::query_scalar("select name from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    let inviter_locale = crate::mailer::user_locale(&st, user.user_id).await;
    let _ = crate::mailer::send(&st, &email, crate::mailer::Template::OrgInviteReminder { org, link: format!("dowze-note://orgs/{id}/join") }, inviter_locale.as_deref()).await;
    Ok(StatusCode::ACCEPTED)
}

async fn stats(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let v: Value = sqlx::query_scalar(
        "select jsonb_build_object(
            'active_members', count(*) filter (where state = 'active'),
            'admins', count(*) filter (where state = 'active' and role = 'admin'),
            'owners', count(*) filter (where state = 'active' and role = 'owner'),
            'pending', count(*) filter (where state = 'pending'),
            'inactive', count(*) filter (where state = 'inactive'),
            'seats_used', count(*) filter (where state in ('active','pending')),
            'seats_max', (select seats_max from orgs where org_id = $1))
         from org_members where org_id = $1",
    )
    .bind(id)
    .fetch_one(&st.db)
    .await?;
    Ok(Json(v))
}

async fn get_controls(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    org_role(&st, id, user.user_id).await?;
    let c: Value = sqlx::query_scalar("select controls from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    // Défauts, validation et forme communs : `rights::policies`.
    Ok(Json(crate::rights::policies::effective(Some(&c))))
}

async fn put_controls(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<Value>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let ent = crate::entitlements::load(&st, user.user_id).await?;
    if !ent.plan.has("admin_controls") {
        return Err(ApiError::capability("admin_controls"));
    }
    crate::rights::policies::validate(&b).map_err(ApiError::invalid)?;
    let b = crate::rights::policies::normalize(b);
    sqlx::query("update orgs set controls = controls || $2 where org_id = $1").bind(id).bind(&b).execute(&st.db).await?;
    audit_event(&st, id, "controls.updated", Some(user.user_id), "org", &id.to_string(), b.clone()).await;
    // Les contrôles s'appliquent aussi côté serveur : rôles réévalués sur les notes ouvertes.
    let members: Vec<Uuid> = sqlx::query_scalar("select user_id from org_members where org_id = $1 and state = 'active' and user_id is not null").bind(id).fetch_all(&st.db).await?;
    for m in &members {
        crate::entitlements::notify_changed(&st, *m).await;
        let notes: Vec<Uuid> = sqlx::query_scalar("select note_id from notes where owner_id = $1 and link_scope = 'public'").bind(m).fetch_all(&st.db).await?;
        for n in notes {
            st.bus.publish(crate::bus::BusEvent::Note { note_id: n, event: crate::bus::NoteEvent::AccessChanged { user_id: None } }).await;
        }
    }
    get_controls(State(st), user, Path(id)).await
}

async fn domains(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let rows: Vec<Value> = sqlx::query_scalar("select to_jsonb(d) - 'org_id' from org_domains d where org_id = $1").bind(id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows })))
}

#[derive(Deserialize)]
struct DomainBody {
    domain: String,
}

async fn add_domain(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<DomainBody>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let d = b.domain.trim().to_lowercase();
    if !d.contains('.') || d.contains('/') || d.contains('@') {
        return Err(ApiError::invalid("domaine invalide"));
    }
    let token = format!("dowze-note-verification={}", random_token());
    sqlx::query("insert into org_domains (org_id, domain, verify_token) values ($1,$2,$3) on conflict (org_id, domain) do update set verify_token = excluded.verify_token")
        .bind(id).bind(&d).bind(&token).execute(&st.db).await?;
    Ok(Json(json!({ "domain": d, "txt_record": token })))
}

async fn verify_domain(State(st): State<AppState>, user: AuthUser, Path((id, domain)): Path<(Uuid, String)>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let token: Option<String> = sqlx::query_scalar("select verify_token from org_domains where org_id = $1 and domain = $2").bind(id).bind(&domain).fetch_optional(&st.db).await?;
    let token = token.ok_or_else(ApiError::not_found)?;
    let ok = st.dns.has_txt(&domain, &token).await;
    if ok {
        sqlx::query("update org_domains set verified_at_ms = $3 where org_id = $1 and domain = $2").bind(id).bind(&domain).bind(st.clock.now_ms()).execute(&st.db).await?;
        audit_event(&st, id, "domain.verified", Some(user.user_id), "domain", &domain, json!({})).await;
    }
    Ok(Json(json!({ "domain": domain, "verified": ok })))
}

async fn join_requests(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let cutoff = st.clock.now_ms() - 7 * 86_400_000;
    let rows: Vec<Value> = sqlx::query_scalar(
        "select jsonb_build_object('request_id', r.request_id, 'user_id', r.user_id, 'email', u.email, 'created_at_ms', r.created_at_ms)
         from org_join_requests r join users u on u.user_id = r.user_id where r.org_id = $1 and r.state = 'pending' and r.created_at_ms > $2",
    )
    .bind(id)
    .bind(cutoff)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows })))
}

async fn request_join(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let domain = email.split('@').nth(1).unwrap_or("").to_string();
    let verified: bool = sqlx::query_scalar("select exists(select 1 from org_domains where org_id = $1 and domain = $2 and verified_at_ms is not null)").bind(id).bind(&domain).fetch_one(&st.db).await?;
    if !verified {
        return Err(ApiError::forbidden());
    }
    let rid = new_id();
    sqlx::query("insert into org_join_requests (request_id, org_id, user_id, state, created_at_ms) values ($1,$2,$3,'pending',$4)").bind(rid).bind(id).bind(user.user_id).bind(st.clock.now_ms()).execute(&st.db).await?;
    Ok(Json(json!({ "request_id": rid })))
}

async fn decide_join(st: &AppState, user: AuthUser, id: Uuid, rid: Uuid, approve: bool) -> ApiResult<StatusCode> {
    require_admin(st, id, user.user_id).await?;
    let cutoff = st.clock.now_ms() - 7 * 86_400_000;
    let uid: Option<Uuid> = sqlx::query_scalar("update org_join_requests set state = $3 where request_id = $1 and org_id = $2 and state = 'pending' and created_at_ms > $4 returning user_id")
        .bind(rid).bind(id).bind(if approve { "approved" } else { "denied" }).bind(cutoff).fetch_optional(&st.db).await?;
    let uid = uid.ok_or_else(ApiError::not_found)?;
    if approve {
        let auto = crate::rights::orgadmin::seat_for_new_member(st, id).await?;
        if auto && !crate::rights::orgadmin::seat_available(st, id).await? {
            return Err(ApiError::conflict("seat_limit_reached", "tous les sièges sont utilisés"));
        }
        let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(uid).fetch_one(&st.db).await?;
        let now = st.clock.now_ms();
        sqlx::query("insert into org_members (org_id, email, user_id, role, state, invited_at_ms, joined_at_ms, seat) values ($1,$2,$3,'member','active',$4,$4,$5) on conflict (org_id, email) do update set state = 'active', joined_at_ms = $4")
            .bind(id).bind(email).bind(uid).bind(now).bind(auto).execute(&st.db).await?;
        audit_event(st, id, "member.joined", Some(user.user_id), "user", &uid.to_string(), json!({ "via": "join_request" })).await;
        crate::entitlements::notify_changed(st, uid).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn approve_join(State(st): State<AppState>, user: AuthUser, Path((id, rid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    decide_join(&st, user, id, rid, true).await
}

async fn deny_join(State(st): State<AppState>, user: AuthUser, Path((id, rid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    decide_join(&st, user, id, rid, false).await
}

#[derive(Deserialize)]
struct AuditQuery {
    cursor: Option<i64>,
    limit: Option<i64>,
}

async fn audit(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, Query(q): Query<AuditQuery>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let ent = crate::entitlements::load(&st, user.user_id).await?;
    if !ent.plan.has("audit_log") {
        return Err(ApiError::capability("audit_log"));
    }
    let limit = q.limit.unwrap_or(100).clamp(1, 200);
    let rows: Vec<(i64, Value)> = sqlx::query_as(
        "select event_id, to_jsonb(a) - 'org_id' from audit_events a where org_id = $1 and ($2::bigint is null or event_id < $2) order by event_id desc limit $3",
    )
    .bind(id)
    .bind(q.cursor)
    .bind(limit)
    .fetch_all(&st.db)
    .await?;
    let next = (rows.len() as i64 == limit).then(|| rows.last().map(|r| r.0)).flatten();
    Ok(Json(json!({ "items": rows.into_iter().map(|r| r.1).collect::<Vec<_>>(), "next_cursor": next })))
}

async fn audit_export(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_admin(&st, id, user.user_id).await?;
    let job = crate::jobs::enqueue(&st, "export", "audit_csv", Some(user.user_id), json!({ "org_id": id })).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "job_id": job }))))
}

fn csv(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Export CSV de l'audit (90 jours).
pub async fn run_audit_export(st: &AppState, job: &Job) -> Result<Value, (String, bool)> {
    let org: Uuid = job.input["org_id"].as_str().and_then(|s| s.parse().ok()).ok_or(("invalid_request".to_string(), false))?;
    let since = st.clock.now_ms() - 90 * 86_400_000;
    type Row = (i64, String, Option<Uuid>, Option<String>, Option<String>, Value, Option<String>, Option<Uuid>, Option<String>, i64);
    let rows: Vec<Row> = sqlx::query_as(
        "select event_id, type, actor_id, target_type, target_id, metadata, ip, device_id, platform, at_ms from audit_events where org_id = $1 and at_ms >= $2 order by event_id",
    )
    .bind(org)
    .bind(since)
    .fetch_all(&st.db)
    .await
    .map_err(|e| (e.to_string(), true))?;
    let mut out = Vec::new();
    let _ = writeln!(out, "event_id,type,actor_id,target_type,target_id,metadata,ip,device_id,platform,at_ms");
    for r in &rows {
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{}",
            r.0,
            csv(&r.1),
            r.2.map(|u| u.to_string()).unwrap_or_default(),
            csv(r.3.as_deref().unwrap_or("")),
            csv(r.4.as_deref().unwrap_or("")),
            csv(&r.5.to_string()),
            csv(r.6.as_deref().unwrap_or("")),
            r.7.map(|u| u.to_string()).unwrap_or_default(),
            csv(r.8.as_deref().unwrap_or("")),
            r.9
        );
    }
    let key = format!("exports/audit/{org}/{}.csv", job.job_id);
    st.store.put(&key, Bytes::from(out)).await.map_err(|e| (e.to_string(), true))?;
    let (url, _) = crate::assets::signed_url(st, "GET", &format!("/v1/blobs/{key}"), None, 7 * 86_400_000);
    Ok(json!({ "object_key": key, "url": url, "events": rows.len() }))
}

async fn templates(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    org_role(&st, id, user.user_id).await?;
    let rows: Vec<Value> = sqlx::query_scalar("select to_jsonb(t) from templates t where org_id = $1 order by created_at_ms").bind(id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows })))
}

#[derive(Deserialize)]
struct TemplateBody {
    title: String,
    category: Option<String>,
    preview_sha512: Option<String>,
    file_sha512: String,
}

async fn add_template(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<TemplateBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_admin(&st, id, user.user_id).await?;
    let tid = new_id();
    sqlx::query("insert into templates (template_id, org_id, title, category, preview_sha512, file_sha512, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7)")
        .bind(tid).bind(id).bind(&b.title).bind(b.category.unwrap_or_else(|| "general".into())).bind(&b.preview_sha512).bind(&b.file_sha512).bind(st.clock.now_ms())
        .execute(&st.db).await?;
    audit_event(&st, id, "template.added", Some(user.user_id), "template", &tid.to_string(), json!({ "title": b.title })).await;
    Ok((StatusCode::CREATED, Json(json!({ "template_id": tid }))))
}

async fn delete_template(State(st): State<AppState>, user: AuthUser, Path((id, tid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    require_admin(&st, id, user.user_id).await?;
    sqlx::query("delete from templates where template_id = $1 and org_id = $2").bind(tid).bind(id).execute(&st.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn licenses(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_admin(&st, id, user.user_id).await?;
    let rows: Vec<Value> = sqlx::query_scalar("select to_jsonb(l) - 'org_id' from org_licenses l where org_id = $1").bind(id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows })))
}

#[derive(Deserialize)]
struct LicenseBody {
    seats: i32,
}

async fn add_license(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<LicenseBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_admin(&st, id, user.user_id).await?;
    if !(1..=100_000).contains(&b.seats) {
        return Err(ApiError::invalid("seats"));
    }
    let lid = new_id();
    let key = format!("DOWZENOTE-{}-{}-{}", random_code(5), random_code(5), random_code(5));
    sqlx::query("insert into org_licenses (license_id, org_id, license_key, seats, created_at_ms) values ($1,$2,$3,$4,$5)").bind(lid).bind(id).bind(&key).bind(b.seats).bind(st.clock.now_ms()).execute(&st.db).await?;
    audit_event(&st, id, "license.created", Some(user.user_id), "license", &lid.to_string(), json!({ "seats": b.seats })).await;
    Ok((StatusCode::CREATED, Json(json!({ "license_id": lid, "license_key": key, "seats": b.seats }))))
}

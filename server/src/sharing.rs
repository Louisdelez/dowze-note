//! Partage et permissions (§7) : membres, invitations, lien `restricted`/`public`, transfert,
//! demandes d'accès, « Partagées avec moi », lecture anonyme par lien.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::{AuthUser, MaybeUser};
use crate::bus::{BusEvent, NoteEvent, UserEvent};
use crate::error::{ApiError, ApiResult};
use crate::library::{fetch_notes, note_audience, publish, require_note_role, touch};
use crate::util::{new_id, normalize_email, random_token, JsonBody, Role};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/notes/{id}/sharing", get(get_sharing))
        .route("/v1/notes/{id}/sharing/link", put(put_link))
        .route("/v1/notes/{id}/sharing/link/rotate", post(rotate_link))
        .route("/v1/notes/{id}/sharing/options", put(put_options))
        .route("/v1/notes/{id}/members", post(invite))
        .route("/v1/notes/{id}/members/{user_id}", patch(patch_member).delete(delete_member))
        .route("/v1/notes/{id}/transfer", post(transfer))
        .route("/v1/notes/{id}/access-requests", post(request_access))
        .route("/v1/notes/{id}/access-requests/{req_id}/approve", post(approve))
        .route("/v1/notes/{id}/access-requests/{req_id}/deny", post(deny))
        .route("/v1/links/{token}", get(open_link))
        .route("/v1/links/{token}/note", get(link_note))
        .route("/v1/links/{token}/assets/{sha}", get(link_asset))
        .route("/v1/shared-with-me", get(shared_with_me))
        .route("/v1/users/search", get(user_search))
}

async fn changed(st: &AppState, note: Uuid, extra_users: &[Uuid], user: Option<Uuid>) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    let mut aud = note_audience(&mut *tx, note).await?;
    aud.extend_from_slice(extra_users);
    let t = touch(&mut tx, now, "note", note, &aud).await?;
    tx.commit().await?;
    publish(st, t).await;
    st.bus.publish(BusEvent::Note { note_id: note, event: NoteEvent::AccessChanged { user_id: user } }).await;
    Ok(())
}

async fn org_link_sharing_allowed(st: &AppState, owner: Uuid) -> ApiResult<bool> {
    let v: Option<Option<bool>> = sqlx::query_scalar(
        "select (o.controls->>'link_sharing')::boolean from org_members m join orgs o on o.org_id = m.org_id
         where m.user_id = $1 and m.state = 'active' and o.deleted_at_ms is null limit 1",
    )
    .bind(owner)
    .fetch_optional(&st.db)
    .await?;
    Ok(v.flatten().unwrap_or(true))
}

async fn get_sharing(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let role = require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let (owner, scope, lrole, token, vcc): (Uuid, String, String, Option<String>, bool) =
        sqlx::query_as("select owner_id, link_scope, link_role, link_token, viewers_can_comment from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    let owner_row: (Uuid, String, String) = sqlx::query_as("select user_id, email, display_name from users where user_id = $1").bind(owner).fetch_one(&st.db).await?;
    let members: Vec<(Uuid, String, String, String, i64)> = sqlx::query_as(
        "select m.user_id, u.email, u.display_name, m.role, m.added_at_ms from note_members m join users u on u.user_id = m.user_id where m.note_id = $1 order by m.added_at_ms",
    )
    .bind(id)
    .fetch_all(&st.db)
    .await?;
    let invited: Vec<(String, String)> = sqlx::query_as("select email, role from note_invites where note_id = $1").bind(id).fetch_all(&st.db).await?;
    let pending: Vec<(Uuid, Uuid, String, i64)> = if role.can_write() {
        sqlx::query_as("select request_id, user_id, role, created_at_ms from access_requests where note_id = $1 and state = 'pending'").bind(id).fetch_all(&st.db).await?
    } else {
        Vec::new()
    };
    Ok(Json(json!({
        "owner": { "user_id": owner_row.0, "email": owner_row.1, "name": owner_row.2 },
        "members": members.iter().map(|m| json!({ "user_id": m.0, "email": m.1, "name": m.2, "role": m.3, "added_at_ms": m.4 })).collect::<Vec<_>>(),
        "invited": invited.iter().map(|i| json!({ "email": i.0, "role": i.1 })).collect::<Vec<_>>(),
        "link": { "scope": scope, "role": lrole, "token": if role.can_write() { token } else { None } },
        "viewers_can_comment": vcc,
        "pending_requests": pending.iter().map(|p| json!({ "request_id": p.0, "user_id": p.1, "role": p.2, "created_at_ms": p.3 })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
struct LinkBody {
    scope: String,
    role: String,
}

async fn put_link(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<LinkBody>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    if !matches!(b.scope.as_str(), "restricted" | "public") || !matches!(b.role.as_str(), "viewer" | "editor") {
        return Err(ApiError::invalid("scope ∈ restricted|public, role ∈ viewer|editor"));
    }
    let (owner, scope, token): (Uuid, String, Option<String>) = sqlx::query_as("select owner_id, link_scope, link_token from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    if b.scope == "public" && scope != "public" {
        let ent = crate::entitlements::require(&st, owner, "link_sharing").await?;
        if !org_link_sharing_allowed(&st, owner).await? {
            return Err(ApiError::new(StatusCode::FORBIDDEN, "blocked_by_org", "partage par lien désactivé par l'organisation"));
        }
        if let Some(max) = ent.plan.limit("max_link_shared_notes") {
            let n: i64 = sqlx::query_scalar("select count(*) from notes where owner_id = $1 and link_scope = 'public' and purged_at_ms is null").bind(owner).fetch_one(&st.db).await?;
            if n >= max {
                return Err(ApiError::new(StatusCode::FORBIDDEN, "link_share_limit", "trop de notes partagées par lien").with_details(json!({ "max_link_shared_notes": max })));
            }
        }
    }
    let token = match (b.scope.as_str(), token) {
        ("public", None) => Some(random_token()),
        (_, t) => t,
    };
    sqlx::query("update notes set link_scope = $2, link_role = $3, link_token = $4 where note_id = $1")
        .bind(id)
        .bind(&b.scope)
        .bind(&b.role)
        .bind(&token)
        .execute(&st.db)
        .await?;
    changed(&st, id, &[], None).await?;
    Ok(Json(json!({ "scope": b.scope, "role": b.role, "token": token, "url": token.as_ref().map(|t| format!("{}/l/{t}", st.cfg.public_url)) })))
}

async fn rotate_link(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    let t = random_token();
    sqlx::query("update notes set link_token = $2 where note_id = $1").bind(id).bind(&t).execute(&st.db).await?;
    // Les visites par l'ancien lien ne donnent plus de droit.
    sqlx::query("delete from link_visits where note_id = $1").bind(id).execute(&st.db).await?;
    changed(&st, id, &[], None).await?;
    Ok(Json(json!({ "token": t })))
}

#[derive(Deserialize)]
struct OptionsBody {
    viewers_can_comment: bool,
}

async fn put_options(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<OptionsBody>) -> ApiResult<StatusCode> {
    require_note_role(&st.db, user.user_id, id, Role::Owner).await?;
    sqlx::query("update notes set viewers_can_comment = $2 where note_id = $1").bind(id).bind(b.viewers_can_comment).execute(&st.db).await?;
    st.bus.publish(BusEvent::Note { note_id: id, event: NoteEvent::AccessChanged { user_id: None } }).await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Invite {
    email: String,
    role: String,
}

#[derive(Deserialize)]
struct InviteBody {
    invites: Vec<Invite>,
    message: Option<String>,
}

async fn invite(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<InviteBody>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    let (owner, title): (Uuid, String) = sqlx::query_as("select owner_id, title from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    let owner_org: Option<(Uuid, serde_json::Value)> = sqlx::query_as(
        "select o.org_id, o.controls from org_members m join orgs o on o.org_id = m.org_id where m.user_id = $1 and m.state = 'active' limit 1",
    )
    .bind(owner)
    .fetch_optional(&st.db)
    .await?;
    let now = st.clock.now_ms();
    let (sender, sender_locale): (String, String) =
        sqlx::query_as("select case when display_name = '' then email else display_name end, locale from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let sender_locale = Some(sender_locale);
    let mut added = Vec::new();
    let mut failed = Vec::new();
    let mut added_users = Vec::new();
    for inv in b.invites {
        let Some(email) = normalize_email(&inv.email) else {
            failed.push(json!({ "email": inv.email, "reason": "invalid_email" }));
            continue;
        };
        let role = if inv.role == "editor" { "editor" } else { "viewer" };
        let target: Option<Uuid> = sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(&email).fetch_optional(&st.db).await?;
        if let Some((org_id, controls)) = &owner_org {
            if controls.get("external_sharing").and_then(Value::as_bool) == Some(false) {
                let same: bool = match target {
                    Some(t) => sqlx::query_scalar("select exists(select 1 from org_members where org_id = $1 and user_id = $2 and state = 'active')")
                        .bind(org_id).bind(t).fetch_one(&st.db).await?,
                    None => false,
                };
                if !same {
                    failed.push(json!({ "email": email, "reason": "blocked_by_org" }));
                    continue;
                }
            }
        }
        let link = format!("{}/v1/notes/{id}", st.cfg.public_url);
        match target {
            Some(t) if t == owner => failed.push(json!({ "email": email, "reason": "already_member" })),
            Some(t) => {
                let r = sqlx::query("insert into note_members (note_id, user_id, role, added_by, added_at_ms) values ($1,$2,$3,$4,$5) on conflict do nothing")
                    .bind(id).bind(t).bind(role).bind(user.user_id).bind(now).execute(&st.db).await?;
                if r.rows_affected() == 0 {
                    failed.push(json!({ "email": email, "reason": "already_member" }));
                    continue;
                }
                added.push(json!({ "email": email, "user_id": t, "role": role }));
                added_users.push(t);
                st.bus.publish(BusEvent::User { user_id: t, event: UserEvent::Notify { json: json!({ "type": "note_shared", "note_id": id, "by": user.user_id, "role": role }).to_string() } }).await;
                let _ = crate::mailer::send(&st, &email, crate::mailer::Template::NoteShared { title: title.clone(), sender: sender.clone(), message: b.message.clone(), link }, sender_locale.as_deref()).await;
            }
            None => {
                sqlx::query("insert into note_invites (note_id, email, role, invited_by, created_at_ms) values ($1,$2,$3,$4,$5) on conflict (note_id, email) do update set role = excluded.role")
                    .bind(id).bind(&email).bind(role).bind(user.user_id).bind(now).execute(&st.db).await?;
                let _ = crate::mailer::send(&st, &email, crate::mailer::Template::NoteInvite { title: title.clone(), sender: sender.clone(), message: b.message.clone(), link: format!("{}/v1/oauth/authorize", st.cfg.public_url) }, sender_locale.as_deref()).await;
                failed.push(json!({ "email": email, "reason": "not_found_invited" }));
            }
        }
    }
    changed(&st, id, &added_users, None).await?;
    Ok(Json(json!({ "added": added, "failed": failed })))
}

#[derive(Deserialize)]
struct RoleBody {
    role: String,
}

async fn patch_member(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>, JsonBody(b): JsonBody<RoleBody>) -> ApiResult<StatusCode> {
    require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    if !matches!(b.role.as_str(), "viewer" | "editor") {
        return Err(ApiError::invalid("role"));
    }
    let r = sqlx::query("update note_members set role = $3 where note_id = $1 and user_id = $2").bind(id).bind(uid).bind(&b.role).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    changed(&st, id, &[], Some(uid)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_member(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    // On peut se retirer soi-même ; sinon il faut le droit d'écriture.
    if uid != user.user_id {
        require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    }
    let r = sqlx::query("delete from note_members where note_id = $1 and user_id = $2").bind(id).bind(uid).execute(&st.db).await?;
    sqlx::query("delete from link_visits where note_id = $1 and user_id = $2").bind(id).bind(uid).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    changed(&st, id, &[uid], Some(uid)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct TransferBody {
    new_owner_id: Uuid,
}

async fn transfer(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<TransferBody>) -> ApiResult<StatusCode> {
    let role = require_note_role(&st.db, user.user_id, id, Role::Owner).await?;
    let (owner, ws_kind): (Uuid, String) = sqlx::query_as("select n.owner_id, w.kind from notes n join workspaces w on w.workspace_id = n.workspace_id where n.note_id = $1")
        .bind(id).fetch_one(&st.db).await?;
    if role != Role::Owner || owner != user.user_id {
        return Err(ApiError::forbidden());
    }
    let is_member: bool = sqlx::query_scalar("select exists(select 1 from note_members where note_id = $1 and user_id = $2)").bind(id).bind(b.new_owner_id).fetch_one(&st.db).await?;
    if !is_member {
        return Err(ApiError::invalid("le nouveau propriétaire doit être membre"));
    }
    crate::entitlements::check_note_limit(&st, b.new_owner_id, 1).await?;
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    if ws_kind == "private" {
        let ws: Uuid = sqlx::query_scalar("select workspace_id from workspaces where owner_id = $1 and kind = 'private'").bind(b.new_owner_id).fetch_one(&mut *tx).await?;
        sqlx::query("update notes set workspace_id = $2, folder_id = null where note_id = $1").bind(id).bind(ws).execute(&mut *tx).await?;
    }
    sqlx::query("update notes set owner_id = $2 where note_id = $1").bind(id).bind(b.new_owner_id).execute(&mut *tx).await?;
    sqlx::query("delete from note_members where note_id = $1 and user_id = $2").bind(id).bind(b.new_owner_id).execute(&mut *tx).await?;
    sqlx::query("insert into note_members (note_id, user_id, role, added_by, added_at_ms) values ($1,$2,'editor',$2,$3) on conflict do nothing")
        .bind(id).bind(user.user_id).bind(now).execute(&mut *tx).await?;
    tx.commit().await?;
    changed(&st, id, &[user.user_id], None).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn request_access(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<RoleBody>) -> ApiResult<Json<Value>> {
    let exists: Option<Uuid> = sqlx::query_scalar("select owner_id from notes where note_id = $1 and purged_at_ms is null").bind(id).fetch_optional(&st.db).await?;
    let owner = exists.ok_or_else(ApiError::not_found)?;
    let rid = new_id();
    sqlx::query("insert into access_requests (request_id, note_id, user_id, role, state, created_at_ms) values ($1,$2,$3,$4,'pending',$5)")
        .bind(rid).bind(id).bind(user.user_id).bind(if b.role == "editor" { "editor" } else { "viewer" }).bind(st.clock.now_ms())
        .execute(&st.db).await?;
    st.bus.publish(BusEvent::User { user_id: owner, event: UserEvent::Notify { json: json!({ "type": "access_request", "note_id": id, "request_id": rid, "by": user.user_id }).to_string() } }).await;
    Ok(Json(json!({ "request_id": rid })))
}

async fn decide(st: &AppState, user: AuthUser, id: Uuid, rid: Uuid, approve: bool) -> ApiResult<StatusCode> {
    require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    let row: Option<(Uuid, String)> = sqlx::query_as("update access_requests set state = $3 where request_id = $1 and note_id = $2 and state = 'pending' returning user_id, role")
        .bind(rid).bind(id).bind(if approve { "approved" } else { "denied" }).fetch_optional(&st.db).await?;
    let (uid, role) = row.ok_or_else(ApiError::not_found)?;
    if approve {
        sqlx::query("insert into note_members (note_id, user_id, role, added_by, added_at_ms) values ($1,$2,$3,$4,$5) on conflict (note_id, user_id) do update set role = excluded.role")
            .bind(id).bind(uid).bind(&role).bind(user.user_id).bind(st.clock.now_ms()).execute(&st.db).await?;
        changed(st, id, &[uid], Some(uid)).await?;
    }
    st.bus.publish(BusEvent::User { user_id: uid, event: UserEvent::Notify { json: json!({ "type": "access_request_decided", "note_id": id, "approved": approve }).to_string() } }).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn approve(State(st): State<AppState>, user: AuthUser, Path((id, rid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    decide(&st, user, id, rid, true).await
}

async fn deny(State(st): State<AppState>, user: AuthUser, Path((id, rid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    decide(&st, user, id, rid, false).await
}

/// Note d'un jeton de lien : `(note_id, title, scope, role, owner)`.
async fn by_token(st: &AppState, token: &str) -> ApiResult<(Uuid, String, String, String, Uuid)> {
    let row: Option<(Uuid, String, String, String, Uuid)> =
        sqlx::query_as("select note_id, title, link_scope, link_role, owner_id from notes where link_token = $1 and purged_at_ms is null and trashed_at_ms is null")
            .bind(token)
            .fetch_optional(&st.db)
            .await?;
    let r = row.ok_or_else(ApiError::not_found)?;
    if r.2 == "public" && !org_link_sharing_allowed(st, r.4).await? {
        return Err(ApiError::not_found());
    }
    Ok(r)
}

async fn open_link(State(st): State<AppState>, MaybeUser(user): MaybeUser, Path(token): Path<String>) -> ApiResult<Json<Value>> {
    let (id, title, scope, lrole, owner) = by_token(&st, &token).await?;
    let owner_name: String = sqlx::query_scalar("select display_name from users where user_id = $1").bind(owner).fetch_one(&st.db).await?;
    let role = match user {
        Some(u) => {
            if scope == "public" && u.user_id != owner {
                let r = sqlx::query("insert into link_visits (note_id, user_id, at_ms) values ($1,$2,$3) on conflict do nothing")
                    .bind(id).bind(u.user_id).bind(st.clock.now_ms()).execute(&st.db).await?;
                if r.rows_affected() > 0 {
                    changed(&st, id, &[u.user_id], Some(u.user_id)).await?;
                }
            }
            crate::library::note_role(&st.db, u.user_id, id).await?.map(|r| r.as_str().to_string())
        }
        None => (scope == "public").then(|| "viewer".to_string()),
    };
    let Some(role) = role else { return Err(ApiError::not_found()) };
    let _ = lrole;
    Ok(Json(json!({ "note_id": id, "title": title, "role": role, "owner_name": owner_name })))
}

async fn link_note(State(st): State<AppState>, Path(token): Path<String>) -> ApiResult<Response> {
    let (id, _, scope, _, _) = by_token(&st, &token).await?;
    if scope != "public" {
        return Err(ApiError::not_found());
    }
    let head: i64 = sqlx::query_scalar("select head_seq from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    let (model, _, _) = crate::sync::compact::materialize(&st, id, head as u64, false).await?;
    let mut r = ([(axum::http::header::CONTENT_TYPE, HeaderValue::from_static(crate::notes::OPS_MIME))], model.snapshot_bytes()).into_response();
    r.headers_mut().insert("dowze-note-up-to-seq", HeaderValue::from(head as u64));
    r.headers_mut().insert("dowze-note-note-id", HeaderValue::from_str(&id.to_string()).expect("ascii"));
    Ok(r)
}

async fn link_asset(State(st): State<AppState>, Path((token, sha)): Path<(String, String)>, headers: HeaderMap) -> ApiResult<Response> {
    let (id, _, scope, _, _) = by_token(&st, &token).await?;
    let sha = sha.to_lowercase();
    let referenced: bool = sqlx::query_scalar("select exists(select 1 from asset_refs r join assets a on a.sha512 = r.sha512 where r.sha512 = $1 and r.note_id = $2 and a.state = 'available')")
        .bind(&sha).bind(id).fetch_one(&st.db).await?;
    if scope != "public" || !referenced {
        return Err(ApiError::not_found());
    }
    crate::assets::serve_blob(&st, &crate::storage::asset_key(&sha), &headers).await
}

async fn shared_with_me(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "select n.note_id from notes n where n.purged_at_ms is null and n.owner_id <> $1
           and (exists(select 1 from note_members m where m.note_id = n.note_id and m.user_id = $1)
                or exists(select 1 from link_visits v where v.note_id = n.note_id and v.user_id = $1))
           and not exists(select 1 from workspace_members wm where wm.workspace_id = n.workspace_id and wm.user_id = $1)",
    )
    .bind(user.user_id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": fetch_notes(&st.db, user.user_id, Some(&ids)).await?, "next_cursor": null })))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

async fn user_search(State(st): State<AppState>, user: AuthUser, Query(q): Query<SearchQuery>) -> ApiResult<Json<Value>> {
    let pat = format!("{}%", q.q.trim().to_lowercase().replace(['%', '_'], ""));
    let rows: Vec<(Uuid, String, String)> = sqlx::query_as(
        "with known as (
            select m.user_id from note_members m join notes n on n.note_id = m.note_id where n.owner_id = $1
            union select n.owner_id from note_members m join notes n on n.note_id = m.note_id where m.user_id = $1
            union select wm2.user_id from workspace_members wm join workspace_members wm2 on wm2.workspace_id = wm.workspace_id where wm.user_id = $1
            union select om2.user_id from org_members om join org_members om2 on om2.org_id = om.org_id where om.user_id = $1 and om2.state = 'active')
         select u.user_id, u.email, u.display_name from users u join known k on k.user_id = u.user_id
         where u.user_id <> $1 and u.deleted_at_ms is null and (u.email like $2 or lower(u.display_name) like $2) limit 20",
    )
    .bind(user.user_id)
    .bind(pat)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "user_id": r.0, "email": r.1, "name": r.2 })).collect::<Vec<_>>() })))
}

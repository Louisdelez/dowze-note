//! Espaces partagés (§8) : création, membres et rôles hérités par tous les dossiers et notes,
//! suppression douce de 30 jours.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::bus::{BusEvent, NoteEvent};
use crate::error::{ApiError, ApiResult};
use crate::library::{publish, touch, workspace_role};
use crate::util::{new_id, normalize_email, JsonBody, Role};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/workspaces", get(list).post(create))
        .route("/v1/workspaces/deleted", get(deleted))
        .route("/v1/workspaces/{id}", patch(update).delete(remove))
        .route("/v1/workspaces/{id}/restore", post(restore))
        .route("/v1/workspaces/{id}/members", get(members).post(add_member))
        .route("/v1/workspaces/{id}/members/{user_id}", patch(patch_member).delete(delete_member))
}

/// Republie tout le contenu d'un espace pour des utilisateurs et réévalue leurs droits.
async fn refresh_for(st: &AppState, ws: Uuid, users: &[Uuid]) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    let mut t = touch(&mut tx, now, "workspace", ws, users).await?;
    let folders: Vec<Uuid> = sqlx::query_scalar("select folder_id from folders where workspace_id = $1").bind(ws).fetch_all(&mut *tx).await?;
    for f in folders {
        t.extend(touch(&mut tx, now, "folder", f, users).await?);
    }
    let notes: Vec<Uuid> = sqlx::query_scalar("select note_id from notes where workspace_id = $1 and purged_at_ms is null").bind(ws).fetch_all(&mut *tx).await?;
    for n in &notes {
        t.extend(touch(&mut tx, now, "note", *n, users).await?);
    }
    tx.commit().await?;
    publish(st, t).await;
    for n in notes {
        for u in users {
            st.bus.publish(BusEvent::Note { note_id: n, event: NoteEvent::AccessChanged { user_id: Some(*u) } }).await;
        }
    }
    Ok(())
}

async fn list(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, String, String, Option<String>, String, String)> = sqlx::query_as(
        "select w.workspace_id, w.kind, w.name, w.description, w.default_role, m.role from workspaces w
         join workspace_members m on m.workspace_id = w.workspace_id and m.user_id = $1 where w.deleted_at_ms is null order by w.created_at_ms",
    )
    .bind(user.user_id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "workspace_id": r.0, "kind": r.1, "name": r.2, "description": r.3, "default_role": r.4, "my_role": r.5 })).collect::<Vec<_>>() })))
}

#[derive(Deserialize)]
struct CreateBody {
    name: String,
    description: Option<String>,
    #[serde(default = "editor")]
    default_role: String,
}

fn editor() -> String {
    "editor".into()
}

async fn create(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<CreateBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    let ent = crate::entitlements::require(&st, user.user_id, "shared_workspaces").await?;
    if b.name.trim().is_empty() || !matches!(b.default_role.as_str(), "viewer" | "editor") {
        return Err(ApiError::invalid("nom ou rôle invalide"));
    }
    let id = new_id();
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    sqlx::query("insert into workspaces (workspace_id, kind, name, description, default_role, owner_id, org_id, created_at_ms, updated_at_ms) values ($1,'shared',$2,$3,$4,$5,$6,$7,$7)")
        .bind(id).bind(b.name.trim()).bind(&b.description).bind(&b.default_role).bind(user.user_id).bind(ent.org_id).bind(now)
        .execute(&mut *tx).await?;
    sqlx::query("insert into workspace_members (workspace_id, user_id, role, added_at_ms) values ($1,$2,'owner',$3)").bind(id).bind(user.user_id).bind(now).execute(&mut *tx).await?;
    let t = touch(&mut tx, now, "workspace", id, &[user.user_id]).await?;
    tx.commit().await?;
    publish(&st, t).await;
    Ok((StatusCode::CREATED, Json(json!({ "workspace_id": id }))))
}

#[derive(Deserialize)]
struct UpdateBody {
    name: Option<String>,
    description: Option<String>,
    default_role: Option<String>,
}

async fn require_ws(st: &AppState, user: Uuid, ws: Uuid, min: Role) -> ApiResult<()> {
    let kind: Option<String> = sqlx::query_scalar("select kind from workspaces where workspace_id = $1").bind(ws).fetch_optional(&st.db).await?;
    if kind.is_none() {
        return Err(ApiError::not_found());
    }
    match workspace_role(&st.db, user, ws).await? {
        None => Err(ApiError::not_found()),
        Some(r) if r < min => Err(ApiError::forbidden()),
        _ => Ok(()),
    }
}

async fn update(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<UpdateBody>) -> ApiResult<StatusCode> {
    require_ws(&st, user.user_id, id, Role::Owner).await?;
    sqlx::query("update workspaces set name = coalesce($2, name), description = coalesce($3, description), default_role = coalesce($4, default_role), updated_at_ms = $5 where workspace_id = $1")
        .bind(id).bind(&b.name).bind(&b.description).bind(&b.default_role).bind(st.clock.now_ms())
        .execute(&st.db).await?;
    let users = crate::library::workspace_audience(&st.db, id).await?;
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    let t = touch(&mut tx, now, "workspace", id, &users).await?;
    tx.commit().await?;
    publish(&st, t).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    require_ws(&st, user.user_id, id, Role::Owner).await?;
    let r = sqlx::query("update workspaces set deleted_at_ms = $2 where workspace_id = $1 and kind = 'shared' and deleted_at_ms is null").bind(id).bind(st.clock.now_ms()).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::invalid("espace privé ou déjà supprimé"));
    }
    let users = crate::library::workspace_audience(&st.db, id).await?;
    refresh_for(&st, id, &users).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn restore(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    let owner: Option<Uuid> = sqlx::query_scalar("select owner_id from workspaces where workspace_id = $1 and deleted_at_ms is not null").bind(id).fetch_optional(&st.db).await?;
    if owner != Some(user.user_id) {
        return Err(ApiError::not_found());
    }
    sqlx::query("update workspaces set deleted_at_ms = null where workspace_id = $1").bind(id).execute(&st.db).await?;
    let users = crate::library::workspace_audience(&st.db, id).await?;
    refresh_for(&st, id, &users).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn deleted(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, String, i64)> = sqlx::query_as("select workspace_id, name, deleted_at_ms from workspaces where owner_id = $1 and deleted_at_ms is not null")
        .bind(user.user_id).fetch_all(&st.db).await?;
    let purge_after = st.cfg.trash_retention_days * 86_400_000;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "workspace_id": r.0, "name": r.1, "deleted_at_ms": r.2, "purge_at_ms": r.2 + purge_after })).collect::<Vec<_>>() })))
}

async fn members(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_ws(&st, user.user_id, id, Role::Viewer).await?;
    let rows: Vec<(Uuid, String, String, String, i64)> = sqlx::query_as(
        "select m.user_id, u.email, u.display_name, m.role, m.added_at_ms from workspace_members m join users u on u.user_id = m.user_id where m.workspace_id = $1 order by m.added_at_ms",
    )
    .bind(id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "user_id": r.0, "email": r.1, "name": r.2, "role": r.3, "added_at_ms": r.4 })).collect::<Vec<_>>() })))
}

#[derive(Deserialize)]
struct MemberBody {
    email: Option<String>,
    user_id: Option<Uuid>,
    role: Option<String>,
}

async fn add_member(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<MemberBody>) -> ApiResult<StatusCode> {
    require_ws(&st, user.user_id, id, Role::Owner).await?;
    let kind: String = sqlx::query_scalar("select kind from workspaces where workspace_id = $1").bind(id).fetch_one(&st.db).await?;
    if kind != "shared" {
        return Err(ApiError::invalid("espace privé"));
    }
    let target = match (b.user_id, b.email.as_deref().and_then(normalize_email)) {
        (Some(u), _) => Some(u),
        (None, Some(e)) => sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(e).fetch_optional(&st.db).await?,
        _ => None,
    };
    let target = target.ok_or_else(ApiError::not_found)?;
    let default: String = sqlx::query_scalar("select default_role from workspaces where workspace_id = $1").bind(id).fetch_one(&st.db).await?;
    let role = b.role.unwrap_or(default);
    if !matches!(role.as_str(), "viewer" | "editor" | "owner") {
        return Err(ApiError::invalid("role"));
    }
    sqlx::query("insert into workspace_members (workspace_id, user_id, role, added_at_ms) values ($1,$2,$3,$4) on conflict (workspace_id, user_id) do update set role = excluded.role")
        .bind(id).bind(target).bind(&role).bind(st.clock.now_ms()).execute(&st.db).await?;
    refresh_for(&st, id, &[target]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct RoleBody {
    role: String,
}

async fn patch_member(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>, JsonBody(b): JsonBody<RoleBody>) -> ApiResult<StatusCode> {
    require_ws(&st, user.user_id, id, Role::Owner).await?;
    if !matches!(b.role.as_str(), "viewer" | "editor" | "owner") {
        return Err(ApiError::invalid("role"));
    }
    let owner: Uuid = sqlx::query_scalar("select owner_id from workspaces where workspace_id = $1").bind(id).fetch_one(&st.db).await?;
    if uid == owner {
        return Err(ApiError::invalid("le créateur de l'espace reste propriétaire"));
    }
    sqlx::query("update workspace_members set role = $3 where workspace_id = $1 and user_id = $2").bind(id).bind(uid).bind(&b.role).execute(&st.db).await?;
    refresh_for(&st, id, &[uid]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_member(State(st): State<AppState>, user: AuthUser, Path((id, uid)): Path<(Uuid, Uuid)>) -> ApiResult<StatusCode> {
    if uid != user.user_id {
        require_ws(&st, user.user_id, id, Role::Owner).await?;
    }
    let owner: Uuid = sqlx::query_scalar("select owner_id from workspaces where workspace_id = $1").bind(id).fetch_one(&st.db).await?;
    if uid == owner {
        return Err(ApiError::invalid("le propriétaire ne peut pas quitter l'espace"));
    }
    sqlx::query("delete from workspace_members where workspace_id = $1 and user_id = $2").bind(id).bind(uid).execute(&st.db).await?;
    refresh_for(&st, id, &[uid]).await?;
    Ok(StatusCode::NO_CONTENT)
}

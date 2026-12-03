//! Modèles, galerie, stickers (§19), support, télémétrie, notes de version (§20), et routes
//! d'exploitation (`/healthz`, `/readyz`, `/metrics`) avec les tâches de maintenance.

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::{AuthUser, MaybeUser};
use crate::error::{ApiError, ApiResult};
use crate::library::require_note_role;
use crate::util::{new_id, valid_sha512, JsonBody, Role};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/templates", get(templates))
        .route("/v1/gallery", get(gallery).post(publish))
        .route("/v1/gallery/{id}", delete(unpublish).get(gallery_item))
        .route("/v1/gallery/{id}/report", post(report))
        .route("/v1/me/stickers", get(stickers).post(add_sticker))
        .route("/v1/me/stickers/{id}", delete(delete_sticker))
        .route("/v1/support/requests", post(support))
        .route("/v1/telemetry/events", post(telemetry))
        .route("/v1/releases", get(releases))
}

/// Routes d'exploitation (réseau interne).
pub fn ops_router() -> Router<AppState> {
    Router::new().route("/healthz", get(healthz)).route("/readyz", get(readyz)).route("/metrics", get(metrics_route))
}

#[derive(Deserialize)]
struct CategoryQuery {
    category: Option<String>,
}

async fn templates(State(st): State<AppState>, Query(q): Query<CategoryQuery>) -> ApiResult<Json<Value>> {
    let rows: Vec<Value> = sqlx::query_scalar(
        "select jsonb_build_object('template_id', template_id, 'title', title, 'preview_sha512', preview_sha512, 'file_sha512', file_sha512, 'category', category)
         from templates where org_id is null and ($1::text is null or category = $1) order by title",
    )
    .bind(q.category)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows })))
}

async fn gallery_blocked(st: &AppState, user: Uuid) -> ApiResult<bool> {
    let v: Option<Option<bool>> = sqlx::query_scalar(
        "select (o.controls->>'gallery')::boolean from org_members m join orgs o on o.org_id = m.org_id where m.user_id = $1 and m.state = 'active' limit 1",
    )
    .bind(user)
    .fetch_optional(&st.db)
    .await?;
    Ok(v.flatten() == Some(false))
}

#[derive(Deserialize)]
struct GalleryQuery {
    query: Option<String>,
    cursor: Option<i64>,
}

async fn gallery(State(st): State<AppState>, MaybeUser(u): MaybeUser, Query(q): Query<GalleryQuery>) -> ApiResult<Json<Value>> {
    if let Some(u) = u {
        if gallery_blocked(&st, u.user_id).await? {
            return Err(ApiError::new(StatusCode::FORBIDDEN, "blocked_by_org", "galerie désactivée"));
        }
    }
    let rows: Vec<(i64, Value)> = sqlx::query_as(
        "select created_at_ms, jsonb_build_object('item_id', item_id, 'title', title, 'created_at_ms', created_at_ms, 'head_seq', head_seq)
         from gallery_items where state = 'published' and ($1::text is null or title ilike '%' || $1 || '%') and ($2::bigint is null or created_at_ms < $2)
         order by created_at_ms desc limit 50",
    )
    .bind(q.query)
    .bind(q.cursor)
    .fetch_all(&st.db)
    .await?;
    let next = (rows.len() == 50).then(|| rows.last().map(|r| r.0)).flatten();
    Ok(Json(json!({ "items": rows.into_iter().map(|r| r.1).collect::<Vec<_>>(), "next_cursor": next })))
}

async fn gallery_item(State(st): State<AppState>, Path(id): Path<Uuid>) -> ApiResult<Response> {
    let key: Option<String> = sqlx::query_scalar("select snapshot_key from gallery_items where item_id = $1 and state = 'published'").bind(id).fetch_optional(&st.db).await?;
    let key = key.ok_or_else(ApiError::not_found)?;
    let data = st.store.get(&key).await?;
    Ok(([(axum::http::header::CONTENT_TYPE, crate::notes::OPS_MIME)], data).into_response())
}

#[derive(Deserialize)]
struct PublishBody {
    note_id: Uuid,
    title: Option<String>,
}

async fn publish(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<PublishBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_note_role(&st.db, user.user_id, b.note_id, Role::Owner).await?;
    if gallery_blocked(&st, user.user_id).await? {
        return Err(ApiError::new(StatusCode::FORBIDDEN, "blocked_by_org", "galerie désactivée"));
    }
    crate::compliance::require_gallery_age(&st, user.user_id).await?;
    let (title, head): (String, i64) = sqlx::query_as("select title, head_seq from notes where note_id = $1").bind(b.note_id).fetch_one(&st.db).await?;
    // Publication d'une note figée : instantané matérialisé.
    let (model, _, _) = crate::sync::compact::materialize(&st, b.note_id, head as u64, false).await?;
    let id = new_id();
    let key = format!("gallery/{id}");
    st.store.put(&key, Bytes::from(model.snapshot_bytes())).await?;
    sqlx::query("insert into gallery_items (item_id, user_id, note_id, title, snapshot_key, head_seq, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7)")
        .bind(id).bind(user.user_id).bind(b.note_id).bind(b.title.unwrap_or(title)).bind(&key).bind(head).bind(st.clock.now_ms())
        .execute(&st.db).await?;
    Ok((StatusCode::CREATED, Json(json!({ "item_id": id }))))
}

async fn unpublish(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    let r = sqlx::query("delete from gallery_items where item_id = $1 and user_id = $2").bind(id).bind(user.user_id).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn report(State(st): State<AppState>, _user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    // Masquée automatiquement après 5 signalements, en attendant la modération.
    sqlx::query("update gallery_items set reports = reports + 1, state = case when reports + 1 >= 5 then 'hidden' else 'reported' end where item_id = $1")
        .bind(id)
        .execute(&st.db)
        .await?;
    Ok(StatusCode::ACCEPTED)
}

async fn stickers(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<Value> = sqlx::query_scalar("select jsonb_build_object('sticker_id', sticker_id, 'name', name, 'sha512', sha512) from stickers where user_id = $1 order by created_at_ms")
        .bind(user.user_id)
        .fetch_all(&st.db)
        .await?;
    Ok(Json(json!({ "items": rows })))
}

#[derive(Deserialize)]
struct StickerBody {
    name: String,
    sha512: String,
}

async fn add_sticker(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<StickerBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    if !valid_sha512(&b.sha512) {
        return Err(ApiError::invalid("sha512"));
    }
    let id = new_id();
    sqlx::query("insert into stickers (sticker_id, user_id, name, sha512, created_at_ms) values ($1,$2,$3,$4,$5)").bind(id).bind(user.user_id).bind(&b.name).bind(&b.sha512).bind(st.clock.now_ms()).execute(&st.db).await?;
    Ok((StatusCode::CREATED, Json(json!({ "sticker_id": id }))))
}

async fn delete_sticker(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    sqlx::query("delete from stickers where sticker_id = $1 and user_id = $2").bind(id).bind(user.user_id).execute(&st.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SupportBody {
    category: String,
    message: String,
    #[serde(default)]
    attachments: Vec<String>,
    diagnostics: Option<Value>,
}

async fn support(State(st): State<AppState>, MaybeUser(u): MaybeUser, JsonBody(b): JsonBody<SupportBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    if !matches!(b.category.as_str(), "performance" | "data_loss" | "billing" | "other") || b.message.len() > 20_000 {
        return Err(ApiError::invalid("category ∈ performance|data_loss|billing|other"));
    }
    let id = new_id();
    sqlx::query("insert into support_requests (ticket_id, user_id, category, message, attachments, diagnostics, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7)")
        .bind(id).bind(u.map(|x| x.user_id)).bind(&b.category).bind(&b.message).bind(json!(b.attachments)).bind(b.diagnostics).bind(st.clock.now_ms())
        .execute(&st.db).await?;
    Ok((StatusCode::CREATED, Json(json!({ "ticket_id": id }))))
}

#[derive(Deserialize)]
struct TelemetryBody {
    consent: bool,
    events: Vec<Value>,
}

async fn telemetry(State(st): State<AppState>, JsonBody(b): JsonBody<TelemetryBody>) -> ApiResult<StatusCode> {
    // Uniquement avec consentement ; rien n'est relié au compte (pas de jeton lu ici).
    if !b.consent {
        return Ok(StatusCode::NO_CONTENT);
    }
    let now = st.clock.now_ms();
    for e in b.events.into_iter().take(500) {
        let mut e = e;
        if let Some(o) = e.as_object_mut() {
            for k in ["user_id", "email", "device_id", "ip"] {
                o.remove(k);
            }
        }
        sqlx::query("insert into telemetry_events (event, at_ms) values ($1,$2)").bind(e).bind(now).execute(&st.db).await?;
    }
    Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize)]
struct ReleasesQuery {
    platform: Option<String>,
}

async fn releases(State(st): State<AppState>, Query(q): Query<ReleasesQuery>) -> ApiResult<Json<Value>> {
    let rows: Vec<Value> = sqlx::query_scalar("select to_jsonb(r) from releases r where ($1::text is null or platform = $1) order by published_at_ms desc limit 50")
        .bind(q.platform)
        .fetch_all(&st.db)
        .await?;
    Ok(Json(json!({ "items": rows })))
}

async fn healthz() -> &'static str {
    "ok"
}

async fn readyz(State(st): State<AppState>) -> Response {
    if st.draining.load(Ordering::Relaxed) {
        return (StatusCode::SERVICE_UNAVAILABLE, "draining").into_response();
    }
    match sqlx::query_scalar::<_, i32>("select 1").fetch_one(&st.db).await {
        Ok(_) => (StatusCode::OK, "ready").into_response(),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "database").into_response(),
    }
}

async fn metrics_route(State(st): State<AppState>) -> Response {
    metrics::gauge!("dowze_note_note_actors").set(st.hub.active_notes() as f64);
    metrics::gauge!("dowze_note_db_pool_size").set(st.db.size() as f64);
    match &st.metrics {
        Some(h) => ([(axum::http::header::CONTENT_TYPE, "text/plain; version=0.0.4")], h.render()).into_response(),
        None => (StatusCode::NOT_FOUND, "métriques désactivées").into_response(),
    }
}

/// Tâches de maintenance périodiques.
pub fn spawn_janitor(st: &AppState) {
    let st = st.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        let mut n: u64 = 0;
        loop {
            tick.tick().await;
            n += 1;
            if st.draining.load(Ordering::Relaxed) {
                break;
            }
            st.rate.sweep();
            let now = st.clock.now_ms();
            let day = 86_400_000;
            let r: anyhow::Result<()> = async {
                // Plans rechargés (modifiables en base sans redémarrage).
                st.plans.reload(&st.db).await?;
                // Tâches bloquées (travailleur arrêté) remises en file.
                sqlx::query("update jobs set state = 'queued', locked_by = null where state = 'running' and locked_at_ms < $1").bind(now - 15 * 60_000).execute(&st.db).await?;
                if n % 10 == 1 {
                    sqlx::query("delete from idempotency_keys where created_at_ms < $1").bind(now - day).execute(&st.db).await?;
                    sqlx::query("delete from oauth_states where expires_at_ms < $1").bind(now).execute(&st.db).await?;
                    sqlx::query("delete from oauth_codes where expires_at_ms < $1").bind(now - day).execute(&st.db).await?;
                    sqlx::query("delete from auth_tokens where expires_at_ms < $1").bind(now - day).execute(&st.db).await?;
                    sqlx::query("delete from library_log where at_ms < $1").bind(now - 30 * day).execute(&st.db).await?;
                    sqlx::query("delete from library_mutations where at_ms < $1").bind(now - 30 * day).execute(&st.db).await?;
                    // Corbeille : purge automatique après la rétention.
                    let purged: Vec<Uuid> = sqlx::query_scalar(
                        "update notes set purged_at_ms = $1, link_token = null where trashed_at_ms < $2 and purged_at_ms is null returning note_id",
                    )
                    .bind(now)
                    .bind(now - st.cfg.trash_retention_days * day)
                    .fetch_all(&st.db)
                    .await?;
                    for id in purged {
                        st.bus.publish(crate::bus::BusEvent::Note { note_id: id, event: crate::bus::NoteEvent::Purged }).await;
                    }
                    // Données des notes purgées.
                    let gone: Vec<Uuid> = sqlx::query_scalar("select note_id from notes where purged_at_ms < $1 and head_seq > 0 limit 100").bind(now - day).fetch_all(&st.db).await?;
                    for id in gone {
                        sqlx::query("delete from note_ops where note_id = $1").bind(id).execute(&st.db).await?;
                        let snaps: Vec<String> = sqlx::query_scalar("delete from note_snapshots where note_id = $1 returning object_key").bind(id).fetch_all(&st.db).await?;
                        for k in snaps {
                            let _ = st.store.delete(&k).await;
                        }
                        sqlx::query("delete from asset_refs where note_id = $1").bind(id).execute(&st.db).await?;
                        sqlx::query("update notes set head_seq = 0 where note_id = $1").bind(id).execute(&st.db).await?;
                    }
                    // Assets sans référence depuis 30 jours.
                    sqlx::query("update assets a set unreferenced_since_ms = $1 where unreferenced_since_ms is null and not exists (select 1 from asset_refs r where r.sha512 = a.sha512)")
                        .bind(now)
                        .execute(&st.db)
                        .await?;
                    let orphans: Vec<(String, String)> = sqlx::query_as("delete from assets where unreferenced_since_ms < $1 returning sha512, object_key").bind(now - 30 * day).fetch_all(&st.db).await?;
                    for (_, k) in orphans {
                        let _ = st.store.delete(&k).await;
                    }
                    // Espaces supprimés depuis 30 jours.
                    sqlx::query("update notes set purged_at_ms = $1 where purged_at_ms is null and workspace_id in (select workspace_id from workspaces where deleted_at_ms < $2)")
                        .bind(now)
                        .bind(now - 30 * day)
                        .execute(&st.db)
                        .await?;
                    crate::account::purge_deleted_accounts(&st).await?;
                    crate::compliance::sweep(&st).await?;
                    let pruned = crate::sync::compact::prune_ops(&st).await?;
                    if pruned > 0 {
                        tracing::info!(pruned, "ops au-delà de la rétention supprimées");
                    }
                }
                Ok(())
            }
            .await;
            if let Err(e) = r {
                tracing::warn!(error = %e, "maintenance en échec");
            }
        }
    });
}

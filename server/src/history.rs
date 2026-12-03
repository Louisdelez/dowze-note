//! Historique de versions (§9), commentaires en lecture (§10), miniatures et index de
//! recherche (§12).
//!
//! Les versions sont calculées par le serveur avec `nb-model` (`Note::history_sessions`) pour
//! que tous les clients voient la même liste : nouvelle version après 10 min sans op, 30 min au
//! plus par version, coupure avant une op qui efface au moins 90 % du texte. `version_id` est le
//! `server_seq` de la dernière op de la version.

use std::collections::HashMap;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use nb_model::note::SessionRules;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::library::require_note_role;
use crate::util::{JsonBody, Role};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/notes/{id}/versions", get(versions))
        .route("/v1/notes/{id}/versions/{vid}/log", get(version_log))
        .route("/v1/notes/{id}/versions/{vid}/restore", post(restore))
        .route("/v1/notes/{id}/comments", get(comments))
        .route("/v1/notes/{id}/thumbnail", put(put_thumbnail).get(get_thumbnail).layer(DefaultBodyLimit::max(600 << 10)))
        .route("/v1/notes/{id}/index/{kind}", put(put_index).layer(DefaultBodyLimit::max(8 << 20)))
        .route("/v1/search", get(search))
}

/// Version calculée.
#[derive(Clone, Debug)]
pub struct Version {
    /// `server_seq` de la dernière op.
    pub version_id: u64,
    /// Début.
    pub start_ms: i64,
    /// Fin.
    pub end_ms: i64,
    /// Ops.
    pub op_count: usize,
    /// Auteurs.
    pub authors: Vec<Uuid>,
}

/// Calcule (ou relit du cache) les versions d'une note.
pub async fn compute_versions(st: &AppState, note: Uuid) -> ApiResult<Arc<Vec<Version>>> {
    let head: i64 = sqlx::query_scalar("select head_seq from notes where note_id = $1").bind(note).fetch_one(&st.db).await?;
    let key = (note, head as u64);
    if let Some(v) = st.versions_cache.get(&key) {
        return Ok(v.clone());
    }
    let (model, map, _) = crate::sync::compact::materialize(st, note, head as u64, true).await?;
    let sessions = model.history_sessions(&SessionRules::default()).map_err(|e| ApiError::internal(e.to_string()))?;
    let seq_of: HashMap<_, _> = map.into_iter().collect();
    let reps: Vec<(i32, Option<Uuid>)> = sqlx::query_as("select replica_id, user_id from replicas where note_id = $1").bind(note).fetch_all(&st.db).await?;
    let user_of: HashMap<u16, Option<Uuid>> = reps.into_iter().map(|(r, u)| (r as u16, u)).collect();
    let out: Vec<Version> = sessions
        .into_iter()
        .filter_map(|s| {
            let mut authors: Vec<Uuid> = s.sites.iter().filter_map(|site| user_of.get(&site.0).copied().flatten()).collect();
            authors.sort();
            authors.dedup();
            Some(Version { version_id: *seq_of.get(&s.last_op)?, start_ms: s.start, end_ms: s.end, op_count: s.op_count, authors })
        })
        .collect();
    let out = Arc::new(out);
    if st.versions_cache.len() > 256 {
        st.versions_cache.clear();
    }
    st.versions_cache.insert(key, out.clone());
    Ok(out)
}

fn version_state(st: &AppState, v: &Version, history_days: i64) -> Option<&'static str> {
    let now = st.clock.now_ms();
    let age = now - v.end_ms;
    if age > st.cfg.history_retention_days * 86_400_000 {
        None
    } else if age > history_days * 86_400_000 {
        Some("locked")
    } else {
        Some("available")
    }
}

async fn history_days(st: &AppState, user: Uuid) -> ApiResult<i64> {
    let e = crate::entitlements::load(st, user).await?;
    Ok(e.plan.limit("history_days").unwrap_or(st.cfg.history_retention_days))
}

#[derive(Deserialize)]
struct VersionsQuery {
    before_ms: Option<i64>,
    limit: Option<usize>,
}

async fn versions(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, Query(q): Query<VersionsQuery>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let days = history_days(&st, user.user_id).await?;
    let all = compute_versions(&st, id).await?;
    let limit = q.limit.unwrap_or(100).min(200);
    let items: Vec<Value> = all
        .iter()
        .rev()
        .filter(|v| q.before_ms.is_none_or(|b| v.start_ms < b))
        .filter_map(|v| {
            version_state(&st, v, days).map(|s| {
                json!({ "version_id": v.version_id, "start_ms": v.start_ms, "end_ms": v.end_ms, "op_count": v.op_count, "authors": v.authors, "state": s })
            })
        })
        .take(limit)
        .collect();
    Ok(Json(json!({ "items": items, "history_days": days })))
}

async fn find_version(st: &AppState, user: Uuid, id: Uuid, vid: u64) -> ApiResult<Version> {
    let days = history_days(st, user).await?;
    let all = compute_versions(st, id).await?;
    let v = all.iter().find(|v| v.version_id == vid).cloned().ok_or_else(ApiError::not_found)?;
    match version_state(st, &v, days) {
        None => Err(ApiError::not_found()),
        Some("locked") => Err(ApiError::capability("history_days")),
        _ => Ok(v),
    }
}

#[derive(Deserialize)]
struct LogQuery {
    after_seq: Option<u64>,
    limit_bytes: Option<usize>,
}

async fn version_log(State(st): State<AppState>, user: AuthUser, Path((id, vid)): Path<(Uuid, u64)>, Query(q): Query<LogQuery>) -> ApiResult<Response> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let v = find_version(&st, user.user_id, id, vid).await?;
    let chunk = crate::notes::log_chunk(&st, id, q.after_seq.unwrap_or(0), Some(v.version_id), q.limit_bytes.unwrap_or(4 << 20)).await?;
    Ok(crate::notes::log_response(&chunk))
}

#[derive(Deserialize)]
struct RestoreBody {
    #[serde(default = "copy")]
    mode: String,
}

fn copy() -> String {
    "copy".into()
}

async fn restore(State(st): State<AppState>, user: AuthUser, Path((id, vid)): Path<(Uuid, u64)>, JsonBody(b): JsonBody<RestoreBody>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    if b.mode != "copy" {
        return Err(ApiError::invalid("seul le mode copy est pris en charge"));
    }
    let v = find_version(&st, user.user_id, id, vid).await?;
    let title: String = sqlx::query_scalar("select title from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    let new = crate::notes::copy_note(&st, user.user_id, id, v.version_id, &format!("{title} (version restaurée)"), None).await?;
    Ok(Json(json!({ "note_id": new })))
}

#[derive(Deserialize)]
struct CommentsQuery {
    state: Option<String>,
}

async fn comments(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, Query(q): Query<CommentsQuery>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let filter = match q.state.as_deref().unwrap_or("open") {
        "open" => "and c.resolved_at_ms is null",
        "resolved" => "and c.resolved_at_ms is not null",
        _ => "",
    };
    let rows: Vec<(String, String, Option<Uuid>, Option<String>, String, String, i64, Option<i64>)> = sqlx::query_as(&format!(
        "select c.comment_id, c.thread_id, c.author_user_id, u.display_name, c.text, c.anchor_summary, c.created_at_ms, c.resolved_at_ms
         from comments c left join users u on u.user_id = c.author_user_id where c.note_id = $1 and not c.deleted {filter} order by c.created_at_ms"
    ))
    .bind(id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({
        "comment_id": r.0, "thread_id": r.1, "author": { "user_id": r.2, "name": r.3 }, "text": r.4,
        "anchor_summary": r.5, "created_at_ms": r.6, "resolved_at_ms": r.7 })).collect::<Vec<_>>() })))
}

fn up_to_seq(h: &HeaderMap) -> ApiResult<i64> {
    h.get("dowze-note-up-to-seq").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).ok_or_else(|| ApiError::invalid("en-tête Dowze-Note-Up-To-Seq requis"))
}

async fn put_thumbnail(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, headers: HeaderMap, body: Bytes) -> ApiResult<StatusCode> {
    require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    let seq = up_to_seq(&headers)?;
    if body.len() > 512 << 10 {
        return Err(ApiError::too_large("invalid_request"));
    }
    let mime = if body.starts_with(b"\x89PNG") {
        "image/png"
    } else if body.len() > 12 && &body[0..4] == b"RIFF" && &body[8..12] == b"WEBP" {
        "image/webp"
    } else {
        return Err(ApiError::unprocessable("invalid_request", "PNG ou WebP attendu"));
    };
    let current: Option<i64> = sqlx::query_scalar("select up_to_seq from thumbnails where note_id = $1").bind(id).fetch_optional(&st.db).await?;
    if current.is_some_and(|c| c > seq) {
        return Err(ApiError::conflict("stale", "miniature plus récente déjà présente"));
    }
    let key = format!("thumbnails/{id}");
    st.store.put(&key, body).await?;
    let now = st.clock.now_ms();
    sqlx::query(
        "insert into thumbnails (note_id, up_to_seq, object_key, mime, updated_at_ms) values ($1,$2,$3,$4,$5)
         on conflict (note_id) do update set up_to_seq = excluded.up_to_seq, mime = excluded.mime, updated_at_ms = excluded.updated_at_ms",
    )
    .bind(id)
    .bind(seq)
    .bind(&key)
    .bind(mime)
    .bind(now)
    .execute(&st.db)
    .await?;
    sqlx::query("update notes set thumbnail_rev = thumbnail_rev + 1 where note_id = $1").bind(id).execute(&st.db).await?;
    let mut tx = st.db.begin().await?;
    let aud = crate::library::note_audience(&mut *tx, id).await?;
    let t = crate::library::touch(&mut tx, now, "note", id, &aud).await?;
    tx.commit().await?;
    crate::library::publish(&st, t).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_thumbnail(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Response> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let row: Option<(i64, String, String)> = sqlx::query_as("select up_to_seq, object_key, mime from thumbnails where note_id = $1").bind(id).fetch_optional(&st.db).await?;
    let (seq, key, mime) = row.ok_or_else(ApiError::not_found)?;
    let data = st.store.get(&key).await?;
    let mut r = ([(header::CONTENT_TYPE, HeaderValue::from_str(&mime).expect("ascii"))], data).into_response();
    r.headers_mut().insert("dowze-note-up-to-seq", HeaderValue::from(seq));
    Ok(r)
}

async fn put_index(State(st): State<AppState>, user: AuthUser, Path((id, kind)): Path<(Uuid, String)>, headers: HeaderMap, body: Bytes) -> ApiResult<StatusCode> {
    require_note_role(&st.db, user.user_id, id, Role::Editor).await?;
    if !matches!(kind.as_str(), "text" | "handwriting" | "pdf" | "transcript") {
        return Err(ApiError::invalid("kind ∈ text|handwriting|pdf|transcript"));
    }
    if kind == "handwriting" {
        let owner: Uuid = sqlx::query_scalar("select owner_id from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
        crate::entitlements::require(&st, owner, "handwriting_search").await?;
    }
    let seq = up_to_seq(&headers)?;
    let is_json = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|c| c.starts_with("application/json"));
    // JSON : `{"pages":[{"page":n,"text":"…"}]}` ; sinon texte UTF-8 brut.
    let content = if is_json {
        let v: Value = serde_json::from_slice(&body)?;
        v["pages"]
            .as_array()
            .map(|ps| ps.iter().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n\u{c}\n"))
            .or_else(|| v["text"].as_str().map(String::from))
            .unwrap_or_default()
    } else {
        String::from_utf8(body.to_vec()).map_err(|_| ApiError::invalid("UTF-8 attendu"))?
    };
    let r = sqlx::query(
        "insert into search_indexes (note_id, kind, up_to_seq, content, updated_at_ms) values ($1,$2,$3,$4,$5)
         on conflict (note_id, kind) do update set up_to_seq = excluded.up_to_seq, content = excluded.content, updated_at_ms = excluded.updated_at_ms
         where search_indexes.up_to_seq <= excluded.up_to_seq",
    )
    .bind(id)
    .bind(&kind)
    .bind(seq)
    .bind(&content)
    .bind(st.clock.now_ms())
    .execute(&st.db)
    .await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::conflict("stale", "index plus récent déjà présent"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    workspace_id: Option<Uuid>,
    limit: Option<i64>,
}

async fn search(State(st): State<AppState>, user: AuthUser, Query(q): Query<SearchQuery>) -> ApiResult<Json<Value>> {
    if q.q.trim().is_empty() {
        return Ok(Json(json!({ "items": [] })));
    }
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    let rows: Vec<(Uuid, String, Option<String>, Option<String>)> = sqlx::query_as(
        "with cand as (
            select n.note_id from notes n join workspace_members wm on wm.workspace_id = n.workspace_id and wm.user_id = $1
            union select note_id from note_members where user_id = $1
            union select note_id from link_visits where user_id = $1),
         q as (select websearch_to_tsquery('simple', $2) as tq)
         select n.note_id, n.title, si.kind,
                ts_headline('simple', si.content, q.tq, 'MaxFragments=2, MaxWords=12, MinWords=4') as snippet
         from notes n join cand c on c.note_id = n.note_id cross join q
         left join search_indexes si on si.note_id = n.note_id and si.tsv @@ q.tq
         where n.purged_at_ms is null and n.trashed_at_ms is null and ($3::uuid is null or n.workspace_id = $3)
           and (si.note_id is not null or to_tsvector('simple', n.title) @@ q.tq or n.title ilike '%' || $2 || '%')
           and note_role($1, n.note_id) is not null
         limit $4",
    )
    .bind(user.user_id)
    .bind(q.q.trim())
    .bind(q.workspace_id)
    .bind(limit * 4)
    .fetch_all(&st.db)
    .await?;
    let mut by_note: Vec<(Uuid, String, Vec<Value>)> = Vec::new();
    for (id, title, kind, snippet) in rows {
        let entry = match by_note.iter_mut().find(|e| e.0 == id) {
            Some(e) => e,
            None => {
                by_note.push((id, title, Vec::new()));
                by_note.last_mut().expect("ajouté")
            }
        };
        if let (Some(k), Some(s)) = (kind, snippet) {
            entry.2.push(json!({ "kind": k, "text": s }));
        }
    }
    by_note.truncate(limit as usize);
    Ok(Json(json!({ "items": by_note.into_iter().map(|(id, t, s)| json!({ "note_id": id, "title": t, "snippets": s })).collect::<Vec<_>>() })))
}

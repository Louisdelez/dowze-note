//! Routes REST des notes (§5.2) : création avec contenu, réplica, journal, envoi hors ligne,
//! instantané, duplication, auteurs.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use nb_proto::{LogChunk, OpBatch, OpResult, OpResults, OpStatus};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::library::{fetch_notes, note_audience, require_note_role, touch, workspace_role};
use crate::sync::code_str;
use crate::sync::compact::{latest_snapshot, materialize, read_ops};
use crate::sync::hub::PushReq;
use crate::util::{new_id, to_nb, JsonBody, Role};
use crate::AppState;

/// Type MIME des corps binaires.
pub const OPS_MIME: &str = "application/vnd.dowze-note.ops";

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/notes", post(create_note).layer(DefaultBodyLimit::max(64 << 20)))
        .route("/v1/notes/{id}", get(get_note))
        .route("/v1/notes/{id}/replica", post(post_replica))
        .route("/v1/notes/{id}/log", get(get_log))
        .route("/v1/notes/{id}/ops", post(post_ops).layer(DefaultBodyLimit::max(5 << 20)))
        .route("/v1/notes/{id}/snapshot", get(get_snapshot))
        .route("/v1/notes/{id}/duplicate", post(duplicate))
        .route("/v1/notes/{id}/authors", get(authors))
}

fn binary(body: Vec<u8>) -> Response {
    ([(header::CONTENT_TYPE, HeaderValue::from_static(OPS_MIME))], body).into_response()
}

/// Résultat d'op en JSON.
pub fn result_json(r: &OpResult) -> Value {
    let id = json!([r.op_id.site.0, r.op_id.counter]);
    match &r.status {
        OpStatus::Accepted { server_seq, server_time_ms } => json!({ "op_id": id, "status": "accepted", "server_seq": server_seq, "server_time_ms": server_time_ms }),
        OpStatus::Duplicate { server_seq, server_time_ms } => json!({ "op_id": id, "status": "duplicate", "server_seq": server_seq, "server_time_ms": server_time_ms }),
        OpStatus::Rejected { error, expected_seq } => json!({ "op_id": id, "status": "rejected",
            "error": { "code": code_str(error.code), "retryable": error.retryable, "retry_after_ms": error.retry_after_ms }, "expected_seq": expected_seq }),
    }
}

async fn require_device(st: &AppState, user: &AuthUser, explicit: Option<Uuid>) -> ApiResult<Uuid> {
    let d = explicit.or(user.device_id).ok_or_else(|| ApiError::invalid("appareil requis (Dowze-Note-Device)"))?;
    let ok: bool = sqlx::query_scalar("select exists(select 1 from devices where device_id = $1 and user_id = $2 and revoked_at_ms is null)")
        .bind(d)
        .bind(user.user_id)
        .fetch_one(&st.db)
        .await?;
    if !ok {
        return Err(ApiError::forbidden());
    }
    Ok(d)
}

#[derive(Deserialize)]
struct CreateMeta {
    note_id: Uuid,
    workspace_id: Uuid,
    folder_id: Option<Uuid>,
    #[serde(default)]
    title: String,
    #[serde(default)]
    created_at_ms: i64,
}

async fn create_note(State(st): State<AppState>, user: AuthUser, mut mp: Multipart) -> ApiResult<Response> {
    let mut meta: Option<CreateMeta> = None;
    let mut ops: Option<OpBatch> = None;
    while let Some(field) = mp.next_field().await.map_err(|e| ApiError::invalid(e.to_string()))? {
        match field.name() {
            Some("meta") => meta = Some(serde_json::from_slice(&field.bytes().await.map_err(|e| ApiError::invalid(e.to_string()))?)?),
            Some("ops") => {
                let b = field.bytes().await.map_err(|e| ApiError::invalid(e.to_string()))?;
                if b.len() > nb_proto::MAX_BATCH_BYTES * 16 {
                    return Err(ApiError::too_large("op_too_large"));
                }
                ops = Some(nb_proto::decode_value(&b).map_err(|e| ApiError::unprocessable("invalid_op", e.to_string()))?);
            }
            _ => {}
        }
    }
    let meta = meta.ok_or_else(|| ApiError::invalid("partie meta manquante"))?;
    let device = require_device(&st, &user, None).await?;
    let existing: Option<Uuid> = sqlx::query_scalar("select owner_id from notes where note_id = $1").bind(meta.note_id).fetch_optional(&st.db).await?;
    if existing.is_some_and(|o| o != user.user_id) {
        return Err(ApiError::conflict("note_exists", "note déjà créée par un autre compte"));
    }
    let created = crate::library::create_note(&st, user.user_id, meta.note_id, meta.workspace_id, meta.folder_id, &meta.title, meta.created_at_ms).await?;
    let wants_zero = ops.as_ref().is_some_and(|b| b.replica_id == 0);
    let replica = st.hub.replica(meta.note_id, device, user.user_id, wants_zero).await?;
    let mut results = Vec::new();
    if let Some(batch) = ops {
        let out = st
            .hub
            .push(meta.note_id, PushReq { conn: 0, user: user.user_id, device: Some(device), role: Role::Owner, replica: Some(replica), ops: batch.ops })
            .await?;
        results = out.results;
    }
    let status = if created { StatusCode::CREATED } else { StatusCode::OK };
    Ok((status, Json(json!({ "note_id": meta.note_id, "replica_id": replica, "results": results.iter().map(result_json).collect::<Vec<_>>() }))).into_response())
}

async fn get_note(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let mut v = fetch_notes(&st.db, user.user_id, Some(&[id])).await?.pop().ok_or_else(ApiError::not_found)?;
    let (size, schema): (i64, i32) = sqlx::query_as("select size_bytes, schema from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    v["size_bytes"] = json!(size);
    v["schema"] = json!(schema);
    Ok(Json(v))
}

#[derive(Deserialize)]
struct ReplicaBody {
    device_id: Option<Uuid>,
}

async fn post_replica(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<ReplicaBody>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let device = require_device(&st, &user, b.device_id).await?;
    let r = st.hub.replica(id, device, user.user_id, false).await?;
    Ok(Json(json!({ "replica_id": r })))
}

#[derive(Deserialize)]
struct LogQuery {
    after_seq: Option<u64>,
    limit_bytes: Option<usize>,
    up_to_seq: Option<u64>,
}

/// Instantané exact au rang `seq` (stocké s'il existe à ce rang, sinon matérialisé depuis la
/// base la plus ancienne nécessaire).
pub async fn snapshot_at(st: &AppState, id: Uuid, seq: u64) -> ApiResult<nb_proto::LogSnapshot> {
    let bytes = match latest_snapshot(st, id, seq).await? {
        Some((s, b)) if s == seq => b.to_vec(),
        _ => materialize(st, id, seq, true).await?.0.snapshot_bytes(),
    };
    Ok(nb_proto::LogSnapshot { up_to_seq: seq, bytes })
}

/// Morceau de journal `(after, upto]` limité en octets. Si les ops demandées commencent avant
/// le journal conservé (rétention), le morceau porte l'instantané au rang qui précède la
/// première op conservée (`LogChunk::snapshot`, protocole 2).
pub async fn log_chunk(st: &AppState, id: Uuid, after: u64, upto: Option<u64>, limit_bytes: usize) -> ApiResult<LogChunk> {
    let head: i64 = sqlx::query_scalar("select head_seq from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    let head = head as u64;
    let upto = upto.unwrap_or(head).min(head);
    let first: Option<i64> = sqlx::query_scalar("select min(server_seq) from note_ops where note_id = $1").bind(id).fetch_one(&st.db).await?;
    // Ops antérieures supprimées après la rétention : le client part de l'instantané.
    let (after, snapshot) = match first {
        Some(f) if (f as u64) > after + 1 => {
            let s = (f as u64 - 1).min(upto);
            (s, Some(snapshot_at(st, id, s).await?))
        }
        _ => (after, None),
    };
    let mut ops = Vec::new();
    let mut size = 0usize;
    let mut cursor = after;
    'outer: while cursor < upto {
        let chunk = read_ops(st, id, cursor, upto, 2_000).await?;
        if chunk.is_empty() {
            break;
        }
        for d in chunk {
            size += d.op.bytes.len() + 32;
            if size > limit_bytes && !ops.is_empty() {
                break 'outer;
            }
            cursor = d.server_seq;
            ops.push(d);
        }
    }
    let to = ops.last().map(|d| d.server_seq).unwrap_or(after);
    Ok(LogChunk { note_id: to_nb(id), from_seq: after + 1, to_seq: to, head_seq: head, ops, snapshot })
}

/// Réponse binaire d'un morceau de journal ; l'en-tête `Dowze-Note-Snapshot-Seq` est conservé pour
/// les outils (le client lit `LogChunk::snapshot`).
pub fn log_response(chunk: &LogChunk) -> Response {
    let mut r = binary(nb_proto::encode_value(chunk));
    if let Some(s) = &chunk.snapshot {
        r.headers_mut().insert("dowze-note-snapshot-seq", HeaderValue::from(s.up_to_seq));
    }
    r
}

async fn get_log(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, Query(q): Query<LogQuery>) -> ApiResult<Response> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let limit = q.limit_bytes.unwrap_or(4 << 20).clamp(64 << 10, 16 << 20);
    let chunk = log_chunk(&st, id, q.after_seq.unwrap_or(0), q.up_to_seq, limit).await?;
    Ok(log_response(&chunk))
}

async fn post_ops(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, body: Bytes) -> ApiResult<Response> {
    if body.len() > nb_proto::MAX_BATCH_BYTES + 4096 {
        return Err(ApiError::too_large("op_too_large"));
    }
    let role = require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let device = require_device(&st, &user, None).await?;
    let batch: OpBatch = nb_proto::decode_value(&body).map_err(|e| ApiError::unprocessable("invalid_op", e.to_string()))?;
    let out = st
        .hub
        .push(id, PushReq { conn: 0, user: user.user_id, device: Some(device), role, replica: Some(batch.replica_id), ops: batch.ops })
        .await?;
    Ok(binary(nb_proto::encode_value(&OpResults { results: out.results, head_seq: out.head_seq })))
}

/// Instantané matérialisé à `head_seq` (ou au plus récent stocké s'il est à jour).
async fn get_snapshot(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Response> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let head: i64 = sqlx::query_scalar("select head_seq from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    let head = head as u64;
    let bytes = match latest_snapshot(&st, id, head).await? {
        Some((s, b)) if s == head => b.to_vec(),
        _ => {
            if let Some(b) = st.snapshot_cache.get(&(id, head)) {
                b.clone()
            } else {
                let (model, _, _) = materialize(&st, id, head, false).await?;
                let b = model.snapshot_bytes();
                if st.snapshot_cache.len() > 64 {
                    st.snapshot_cache.clear();
                }
                st.snapshot_cache.insert((id, head), b.clone());
                b
            }
        }
    };
    let mut r = ([(header::CONTENT_TYPE, HeaderValue::from_static(OPS_MIME))], bytes).into_response();
    r.headers_mut().insert("dowze-note-up-to-seq", HeaderValue::from(head));
    Ok(r)
}

/// Copie une note jusqu'à `upto` (duplication, restauration de version) : les ops gardent leurs
/// identifiants (même historique causal) ; les réplicas d'origine sont détachés de leurs
/// appareils, qui reçoivent un nouveau réplica dans la copie.
pub async fn copy_note(st: &AppState, user: Uuid, src: Uuid, upto: u64, title: &str, folder: Option<Uuid>) -> ApiResult<Uuid> {
    let (ws, src_folder): (Uuid, Option<Uuid>) = sqlx::query_as("select workspace_id, folder_id from notes where note_id = $1").bind(src).fetch_one(&st.db).await?;
    let ws = if workspace_role(&st.db, user, ws).await?.is_some_and(|r| r >= Role::Editor) {
        ws
    } else {
        sqlx::query_scalar("select workspace_id from workspaces where owner_id = $1 and kind = 'private'").bind(user).fetch_one(&st.db).await?
    };
    crate::entitlements::check_note_limit(st, user, 1).await?;
    let new = new_id();
    let now = st.clock.now_ms();
    let snapshot = latest_snapshot(st, src, upto).await?;
    let mut tx = st.db.begin().await?;
    let first: Option<i64> = sqlx::query_scalar("select min(server_seq) from note_ops where note_id = $1").bind(src).fetch_one(&mut *tx).await?;
    sqlx::query(
        "insert into notes (note_id, workspace_id, folder_id, owner_id, title, created_at_ms, updated_at_ms, head_seq, last_server_time_ms, has_audio, schema)
         select $2, $3, $4, $5, $6, $7, $7, $8, (select coalesce(max(server_time_ms), 0) from note_ops where note_id = $1 and server_seq <= $8), has_audio, schema
         from notes where note_id = $1",
    )
    .bind(src)
    .bind(new)
    .bind(ws)
    .bind(folder.or(src_folder).filter(|_| true))
    .bind(user)
    .bind(title)
    .bind(now)
    .bind(upto as i64)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "insert into note_ops (note_id, server_seq, replica_id, counter, seq, client_time_ms, server_time_ms, audio_time_ms, kind, neutral, body)
         select $2, server_seq, replica_id, counter, seq, client_time_ms, server_time_ms, audio_time_ms, kind, neutral, body
         from note_ops where note_id = $1 and server_seq <= $3",
    )
    .bind(src)
    .bind(new)
    .bind(upto as i64)
    .execute(&mut *tx)
    .await?;
    // État des réplicas à `upto` (rangs et compteurs maximaux des ops copiées ; instantané inclus).
    sqlx::query(
        "insert into replicas (note_id, replica_id, device_id, user_id, last_seq, last_counter, created_at_ms)
         select $2, r.replica_id, null, r.user_id,
                coalesce((select max(seq) from note_ops o where o.note_id = $1 and o.replica_id = r.replica_id and o.server_seq <= $3), case when $4 then r.last_seq else 0 end),
                coalesce((select max(counter) from note_ops o where o.note_id = $1 and o.replica_id = r.replica_id and o.server_seq <= $3), case when $4 then r.last_counter else 0 end),
                $5
         from replicas r where r.note_id = $1",
    )
    .bind(src)
    .bind(new)
    .bind(upto as i64)
    .bind(first.is_some_and(|f| f > 1))
    .bind(now)
    .execute(&mut *tx)
    .await?;
    sqlx::query("delete from replicas where note_id = $1 and last_seq = 0").bind(new).execute(&mut *tx).await?;
    sqlx::query("insert into asset_refs (sha512, note_id, created_at_ms) select sha512, $2, $3 from asset_refs where note_id = $1 on conflict do nothing")
        .bind(src)
        .bind(new)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    let aud = note_audience(&mut *tx, new).await?;
    let touched = touch(&mut tx, now, "note", new, &aud).await?;
    tx.commit().await?;
    if let Some((seq, bytes)) = snapshot {
        let key = format!("snapshots/{new}/{seq:012}");
        let size = bytes.len() as i64;
        st.store.put(&key, bytes).await?;
        sqlx::query("insert into note_snapshots (note_id, up_to_seq, object_key, size_bytes, created_at_ms) values ($1,$2,$3,$4,$5)")
            .bind(new)
            .bind(seq as i64)
            .bind(key)
            .bind(size)
            .bind(now)
            .execute(&st.db)
            .await?;
    }
    crate::library::publish(st, touched).await;
    Ok(new)
}

#[derive(Deserialize)]
struct DuplicateBody {
    title: Option<String>,
    folder_id: Option<Uuid>,
}

async fn duplicate(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<DuplicateBody>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let (title, head): (String, i64) = sqlx::query_as("select title, head_seq from notes where note_id = $1").bind(id).fetch_one(&st.db).await?;
    let t = b.title.unwrap_or_else(|| format!("{title} (copie)"));
    let new = copy_note(&st, user.user_id, id, head as u64, &t, b.folder_id).await?;
    Ok(Json(json!({ "note_id": new })))
}

async fn authors(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, _h: HeaderMap) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let rows: Vec<(i32, Option<Uuid>, Option<String>, Option<String>)> = sqlx::query_as(
        "select r.replica_id, r.user_id, u.display_name, u.avatar_url from replicas r left join users u on u.user_id = r.user_id
         where r.note_id = $1 order by r.replica_id",
    )
    .bind(id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!(rows
        .into_iter()
        .map(|(r, u, n, a)| json!({ "replica_id": r, "user_id": u, "display_name": n.unwrap_or_default(), "avatar_url": a }))
        .collect::<Vec<_>>())))
}

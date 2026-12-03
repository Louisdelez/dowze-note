//! Assets adressés par SHA-512 (§6) : préparation, téléversement direct ou par parties,
//! assemblage vérifié, déduplication globale, accès par référence, URL signées.

use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::{AuthUser, MaybeUser};
use crate::bus::{BusEvent, NoteEvent};
use crate::error::{ApiError, ApiResult};
use crate::library::{note_role, require_note_role};
use crate::storage::{asset_key, sha512_hex};
use crate::util::{sign, valid_sha512, verify_sig, JsonBody, Role};
use crate::AppState;

/// Taille maximale d'un téléversement direct.
pub const DIRECT_MAX: u64 = 64 << 20;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/assets/prepare", post(prepare))
        .route("/v1/assets/{sha}", put(put_direct).get(get_asset).head(head_asset).layer(DefaultBodyLimit::max(DIRECT_MAX as usize + 1024)))
        .route("/v1/assets/{sha}/upload", put(put_signed).layer(DefaultBodyLimit::max(DIRECT_MAX as usize + 1024)))
        .route("/v1/assets/{sha}/parts/{n}", put(put_part).layer(DefaultBodyLimit::max(80 << 20)))
        .route("/v1/assets/{sha}/complete", post(complete))
        .route("/v1/blobs/{*key}", get(get_blob))
}

const MIME_ALLOWED: &[&str] = &[
    "image/", "audio/", "video/", "application/pdf", "text/plain", "text/markdown", "text/csv", "application/vnd.dowze-note", "application/msword",
    "application/vnd.ms-", "application/vnd.openxmlformats-officedocument", "application/zip", "application/octet-stream",
];

fn mime_ok(m: &str) -> bool {
    MIME_ALLOWED.iter().any(|p| m.starts_with(p))
}

/// URL signée (méthode, chemin, expiration, utilisateur).
pub fn signed_url(st: &AppState, method: &str, path: &str, user: Option<Uuid>, ttl_ms: i64) -> (String, i64) {
    let exp = st.clock.now_ms() + ttl_ms;
    let uid = user.map(|u| u.to_string()).unwrap_or_default();
    let sig = sign(&st.cfg.signing_secret, &format!("{method}|{path}|{exp}|{uid}"));
    let sep = if path.contains('?') { '&' } else { '?' };
    (format!("{}{path}{sep}exp={exp}&uid={uid}&sig={sig}", st.cfg.public_url), exp)
}

#[derive(Deserialize)]
struct SigQuery {
    exp: i64,
    #[serde(default)]
    uid: String,
    sig: String,
}

fn check_signed(st: &AppState, method: &str, path: &str, q: &SigQuery) -> ApiResult<Option<Uuid>> {
    if q.exp < st.clock.now_ms() || !verify_sig(&st.cfg.signing_secret, &format!("{method}|{path}|{}|{}", q.exp, q.uid), &q.sig) {
        return Err(ApiError::forbidden());
    }
    Ok(q.uid.parse().ok())
}

#[derive(Deserialize)]
struct PrepareBody {
    sha512: String,
    size_bytes: u64,
    mime: String,
    note_id: Uuid,
}

async fn prepare(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<PrepareBody>) -> ApiResult<Json<Value>> {
    let sha = b.sha512.to_lowercase();
    if !valid_sha512(&sha) {
        return Err(ApiError::invalid("sha512 invalide"));
    }
    require_note_role(&st.db, user.user_id, b.note_id, Role::Editor).await?;
    if !mime_ok(&b.mime) {
        return Err(ApiError::unprocessable("invalid_request", "type MIME refusé"));
    }
    let ent = crate::entitlements::load(&st, user.user_id).await?;
    let plan_max = ent.plan.limit("max_asset_bytes").map(|v| v as u64).unwrap_or(u64::MAX);
    if b.size_bytes > st.cfg.max_asset_bytes.min(plan_max) {
        return Err(ApiError::too_large("asset_too_large").with_details(json!({ "max_asset_bytes": st.cfg.max_asset_bytes.min(plan_max) })));
    }
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    sqlx::query(
        "insert into assets (sha512, size_bytes, mime, state, object_key, created_by, created_at_ms) values ($1,$2,$3,'uploading',$4,$5,$6)
         on conflict (sha512) do nothing",
    )
    .bind(&sha)
    .bind(b.size_bytes as i64)
    .bind(&b.mime)
    .bind(asset_key(&sha))
    .bind(user.user_id)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    sqlx::query("insert into asset_refs (sha512, note_id, created_at_ms) values ($1,$2,$3) on conflict do nothing")
        .bind(&sha)
        .bind(b.note_id)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    sqlx::query("update assets set unreferenced_since_ms = null where sha512 = $1").bind(&sha).execute(&mut *tx).await?;
    let state: String = sqlx::query_scalar("select state from assets where sha512 = $1").bind(&sha).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    if state == "available" {
        metrics::counter!("dowze_note_asset_dedup_total").increment(1);
        st.bus.publish(BusEvent::Note { note_id: b.note_id, event: NoteEvent::AssetAvailable { sha512: sha } }).await;
        return Ok(Json(json!({ "state": "present" })));
    }
    let part_size = st.cfg.upload_part_bytes;
    let (url, exp) = if b.size_bytes <= DIRECT_MAX {
        signed_url(&st, "PUT", &format!("/v1/assets/{sha}/upload"), Some(user.user_id), 3_600_000)
    } else {
        (format!("{}/v1/assets/{sha}/parts/{{n}}", st.cfg.public_url), now + 24 * 3_600_000)
    };
    Ok(Json(json!({ "state": "upload", "upload": {
        "url": url, "method": "PUT", "headers": { "content-type": b.mime }, "expires_at_ms": exp,
        "part_size": part_size, "multipart": b.size_bytes > DIRECT_MAX,
        "complete_url": format!("{}/v1/assets/{sha}/complete", st.cfg.public_url),
    } })))
}

async fn may_upload(st: &AppState, user: Uuid, sha: &str) -> ApiResult<(u64, String)> {
    let row: Option<(i64, String)> = sqlx::query_as(
        "select a.size_bytes, a.state from assets a where a.sha512 = $1 and exists (
            select 1 from asset_refs r where r.sha512 = a.sha512 and note_role($2, r.note_id) in ('owner', 'editor'))",
    )
    .bind(sha)
    .bind(user)
    .fetch_optional(&st.db)
    .await?;
    let (size, state) = row.ok_or_else(ApiError::not_found)?;
    Ok((size as u64, state))
}

async fn mark_available(st: &AppState, sha: &str, size: u64) -> ApiResult<()> {
    let now = st.clock.now_ms();
    sqlx::query("update assets set state = 'available', size_bytes = $2, available_at_ms = $3 where sha512 = $1")
        .bind(sha)
        .bind(size as i64)
        .bind(now)
        .execute(&st.db)
        .await?;
    let notes: Vec<Uuid> = sqlx::query_scalar("select note_id from asset_refs where sha512 = $1").bind(sha).fetch_all(&st.db).await?;
    for n in notes {
        st.bus.publish(BusEvent::Note { note_id: n, event: NoteEvent::AssetAvailable { sha512: sha.to_string() } }).await;
    }
    metrics::counter!("dowze_note_assets_stored_total").increment(1);
    Ok(())
}

async fn store_direct(st: &AppState, user: Uuid, sha: &str, body: Bytes) -> ApiResult<Json<Value>> {
    let (declared, state) = may_upload(st, user, sha).await?;
    if state == "available" {
        return Ok(Json(json!({ "state": "available" })));
    }
    if body.len() as u64 > DIRECT_MAX {
        return Err(ApiError::too_large("asset_too_large"));
    }
    let actual = sha512_hex(&body);
    if actual != sha {
        return Err(ApiError::unprocessable("hash_mismatch", "SHA-512 différent du contenu"));
    }
    let _ = declared;
    let size = body.len() as u64;
    st.store.put(&asset_key(sha), body).await?;
    mark_available(st, sha, size).await?;
    Ok(Json(json!({ "state": "available" })))
}

async fn put_direct(State(st): State<AppState>, user: AuthUser, Path(sha): Path<String>, body: Bytes) -> ApiResult<Json<Value>> {
    store_direct(&st, user.user_id, &sha.to_lowercase(), body).await
}

async fn put_signed(State(st): State<AppState>, Path(sha): Path<String>, Query(q): Query<SigQuery>, body: Bytes) -> ApiResult<Json<Value>> {
    let sha = sha.to_lowercase();
    let user = check_signed(&st, "PUT", &format!("/v1/assets/{sha}/upload"), &q)?.ok_or_else(ApiError::forbidden)?;
    store_direct(&st, user, &sha, body).await
}

async fn put_part(State(st): State<AppState>, user: AuthUser, Path((sha, n)): Path<(String, u32)>, body: Bytes) -> ApiResult<StatusCode> {
    let sha = sha.to_lowercase();
    let (declared, state) = may_upload(&st, user.user_id, &sha).await?;
    if state == "available" {
        return Ok(StatusCode::NO_CONTENT);
    }
    if body.len() as u64 > st.cfg.upload_part_bytes.max(5 << 20) + 1024 || u64::from(n) * st.cfg.upload_part_bytes > declared + st.cfg.upload_part_bytes {
        return Err(ApiError::too_large("asset_too_large"));
    }
    let key = format!("uploads/{sha}/{n:06}");
    let size = body.len() as i64;
    st.store.put(&key, body).await?;
    sqlx::query(
        "insert into asset_parts (sha512, part_no, size_bytes, object_key) values ($1,$2,$3,$4)
         on conflict (sha512, part_no) do update set size_bytes = excluded.size_bytes",
    )
    .bind(&sha)
    .bind(n as i32)
    .bind(size)
    .bind(&key)
    .execute(&st.db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct CompleteBody {
    parts: Vec<u32>,
}

async fn complete(State(st): State<AppState>, user: AuthUser, Path(sha): Path<String>, JsonBody(b): JsonBody<CompleteBody>) -> ApiResult<Json<Value>> {
    let sha = sha.to_lowercase();
    let (declared, state) = may_upload(&st, user.user_id, &sha).await?;
    if state == "available" {
        return Ok(Json(json!({ "state": "available" })));
    }
    let rows: Vec<(i32, String)> = sqlx::query_as("select part_no, object_key from asset_parts where sha512 = $1 and part_no = any($2) order by part_no")
        .bind(&sha)
        .bind(b.parts.iter().map(|p| *p as i32).collect::<Vec<_>>())
        .fetch_all(&st.db)
        .await?;
    if rows.len() != b.parts.len() {
        return Err(ApiError::invalid("parties manquantes"));
    }
    let mut ordered = b.parts.clone();
    ordered.sort_unstable();
    let keys: Vec<String> = ordered.iter().map(|n| rows.iter().find(|(p, _)| *p as u32 == *n).map(|r| r.1.clone()).unwrap_or_default()).collect();
    let dest = asset_key(&sha);
    let assembled = st.store.assemble(&keys, &dest).await?;
    if assembled.sha512 != sha {
        st.store.delete(&dest).await?;
        return Err(ApiError::unprocessable("hash_mismatch", "SHA-512 différent du contenu assemblé"));
    }
    if assembled.size > st.cfg.max_asset_bytes || assembled.size != declared {
        tracing::info!(declared, actual = assembled.size, "taille déclarée différente");
    }
    mark_available(&st, &sha, assembled.size).await?;
    for k in keys {
        let _ = st.store.delete(&k).await;
    }
    sqlx::query("delete from asset_parts where sha512 = $1").bind(&sha).execute(&st.db).await?;
    Ok(Json(json!({ "state": "available" })))
}

async fn head_asset(State(st): State<AppState>, MaybeUser(_u): MaybeUser, Path(sha): Path<String>) -> ApiResult<Response> {
    let sha = sha.to_lowercase();
    let state: Option<String> = sqlx::query_scalar("select state from assets where sha512 = $1").bind(&sha).fetch_optional(&st.db).await?;
    let state = state.ok_or_else(ApiError::not_found)?;
    let parts: Vec<i32> = sqlx::query_scalar("select part_no from asset_parts where sha512 = $1 order by part_no").bind(&sha).fetch_all(&st.db).await?;
    let mut r = StatusCode::OK.into_response();
    r.headers_mut().insert("asset-state", HeaderValue::from_str(if state == "available" { "available" } else { "uploading" }).expect("ascii"));
    let list = parts.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(",");
    r.headers_mut().insert("upload-parts", HeaderValue::from_str(&list).expect("ascii"));
    Ok(r)
}

#[derive(Deserialize)]
struct GetQuery {
    note_id: Option<Uuid>,
    #[serde(default)]
    direct: bool,
}

/// Vrai si l'utilisateur peut lire une note qui référence l'asset.
pub async fn can_read_asset(st: &AppState, user: Uuid, sha: &str, note: Option<Uuid>) -> ApiResult<bool> {
    if let Some(n) = note {
        let referenced: bool = sqlx::query_scalar("select exists(select 1 from asset_refs where sha512 = $1 and note_id = $2)").bind(sha).bind(n).fetch_one(&st.db).await?;
        return Ok(referenced && note_role(&st.db, user, n).await?.is_some());
    }
    Ok(sqlx::query_scalar("select exists(select 1 from asset_refs where sha512 = $1 and note_role($2, note_id) is not null)")
        .bind(sha)
        .bind(user)
        .fetch_one(&st.db)
        .await?)
}

async fn get_asset(State(st): State<AppState>, user: AuthUser, Path(sha): Path<String>, Query(q): Query<GetQuery>, headers: HeaderMap) -> ApiResult<Response> {
    let sha = sha.to_lowercase();
    if !can_read_asset(&st, user.user_id, &sha, q.note_id).await? {
        return Err(ApiError::not_found());
    }
    let state: Option<String> = sqlx::query_scalar("select state from assets where sha512 = $1").bind(&sha).fetch_optional(&st.db).await?;
    if state.as_deref() != Some("available") {
        return Err(ApiError::conflict("conflict_retry", "asset en cours de téléversement").retry_after(2000));
    }
    let key = asset_key(&sha);
    if q.direct {
        return serve_blob(&st, &key, &headers).await;
    }
    if let Some(u) = st.store.presign_get(&key, Duration::from_secs(300)).await {
        return Ok(Redirect::to(&u).into_response());
    }
    let (url, _) = signed_url(&st, "GET", &format!("/v1/blobs/{key}"), None, 300_000);
    Ok(Redirect::to(&url).into_response())
}

async fn get_blob(State(st): State<AppState>, Path(key): Path<String>, Query(q): Query<SigQuery>, headers: HeaderMap) -> ApiResult<Response> {
    check_signed(&st, "GET", &format!("/v1/blobs/{key}"), &q)?;
    serve_blob(&st, &key, &headers).await
}

/// Sert un objet avec prise en charge d'une plage `Range: bytes=a-b`.
pub async fn serve_blob(st: &AppState, key: &str, headers: &HeaderMap) -> ApiResult<Response> {
    let size = st.store.size(key).await?.ok_or_else(ApiError::not_found)?;
    let range = headers.get(header::RANGE).and_then(|v| v.to_str().ok()).and_then(|r| r.strip_prefix("bytes=")).and_then(|r| {
        let (a, b) = r.split_once('-')?;
        let (start, end) = match (a.parse::<u64>().ok(), b.parse::<u64>().ok()) {
            (Some(s), Some(e)) => (s, e.min(size.saturating_sub(1))),
            (Some(s), None) => (s, size.saturating_sub(1)),
            (None, Some(n)) => (size.saturating_sub(n), size.saturating_sub(1)),
            _ => return None,
        };
        (start <= end && end < size).then_some((start, end))
    });
    match range {
        Some((s, e)) => {
            let data = st.store.get_range(key, s..e + 1).await?;
            let mut r = (StatusCode::PARTIAL_CONTENT, data).into_response();
            r.headers_mut().insert(header::CONTENT_RANGE, HeaderValue::from_str(&format!("bytes {s}-{e}/{size}")).expect("ascii"));
            r.headers_mut().insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
            Ok(r)
        }
        None => {
            let stream = st.store.stream(key).await?;
            let mut r = Response::new(Body::from_stream(stream));
            r.headers_mut().insert(header::CONTENT_LENGTH, HeaderValue::from(size));
            r.headers_mut().insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
            Ok(r)
        }
    }
}

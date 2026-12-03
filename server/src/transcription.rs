//! Transcription (§14) : tâche sur un enregistrement (asset) et transcription en direct par
//! WebSocket dédié (ou variante HTTP par morceaux), avec reprise idempotente par `chunk_index`.
//! Reconnaissance d'écriture serveur (§15) dans le même module (fournisseurs derrière traits).
//!
//! Fournisseurs : [`FakeTranscriber`] (démonstration, tests) et [`HttpTranscriber`] (point de
//! terminaison compatible « audio/transcriptions » au format `verbose_json`, par exemple un
//! serveur Whisper auto-hébergé ; non testé contre un service réel).

use std::time::Duration;

use async_trait::async_trait;
use axum::body::Bytes;
use axum::extract::ws::{Message as WsMessage, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::jobs::Job;
use crate::library::require_note_role;
use crate::util::{new_id, JsonBody, Role};
use crate::AppState;

/// Segment transcrit.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Segment {
    /// Début (ms).
    pub start_ms: i64,
    /// Fin (ms).
    pub end_ms: i64,
    /// Texte.
    pub text: String,
    /// Locuteur.
    pub speaker: Option<String>,
    /// Confiance.
    pub confidence: Option<f32>,
}

/// Transcription complète.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transcript {
    /// Langue détectée.
    pub language: String,
    /// Durée de l'audio (ms).
    pub duration_ms: i64,
    /// Segments.
    pub segments: Vec<Segment>,
}

/// Échec de transcription.
#[derive(Debug)]
pub enum TranscribeError {
    /// Pas de parole.
    NoSpeech,
    /// Audio illisible.
    Unreadable,
    /// Service occupé (réessayable).
    Busy,
}

/// Fournisseur de transcription.
#[async_trait]
pub trait Transcriber: Send + Sync + 'static {
    /// Transcrit un fichier audio.
    async fn transcribe(&self, audio: Bytes, mime: &str, language: Option<&str>, diarize: bool) -> Result<Transcript, TranscribeError>;
    /// Transcrit un morceau en direct : segments finals (et éventuellement provisoires).
    async fn live_chunk(&self, chunk_index: u32, start_ms: i64, audio: &[u8], language: Option<&str>) -> Result<Vec<Segment>, TranscribeError>;
}

/// Fournisseur de démonstration.
pub struct FakeTranscriber;

#[async_trait]
impl Transcriber for FakeTranscriber {
    async fn transcribe(&self, audio: Bytes, _mime: &str, language: Option<&str>, diarize: bool) -> Result<Transcript, TranscribeError> {
        if audio.len() < 64 {
            return Err(TranscribeError::Unreadable);
        }
        // Estimation : Opus 64 kbit/s ≈ 8 000 octets par seconde.
        let duration_ms = (audio.len() as i64 * 1000 / 8000).max(1000);
        let n = (duration_ms / 10_000).max(1);
        let segments = (0..n)
            .map(|i| Segment {
                start_ms: i * 10_000,
                end_ms: ((i + 1) * 10_000).min(duration_ms),
                text: format!("Segment {} de la transcription de démonstration.", i + 1),
                speaker: diarize.then(|| format!("S{}", i % 2 + 1)),
                confidence: Some(0.5),
            })
            .collect();
        Ok(Transcript { language: language.filter(|l| *l != "auto").unwrap_or("fr").into(), duration_ms, segments })
    }

    async fn live_chunk(&self, chunk_index: u32, start_ms: i64, audio: &[u8], _language: Option<&str>) -> Result<Vec<Segment>, TranscribeError> {
        let dur = (audio.len() as i64 * 1000 / 8000).max(100);
        Ok(vec![Segment { start_ms, end_ms: start_ms + dur, text: format!("[morceau {chunk_index}]"), speaker: None, confidence: Some(0.5) }])
    }
}

/// Point de terminaison HTTP compatible `audio/transcriptions` (`verbose_json`).
pub struct HttpTranscriber {
    /// Client.
    pub http: reqwest::Client,
    /// URL complète.
    pub url: String,
    /// Jeton facultatif.
    pub token: Option<String>,
}

#[async_trait]
impl Transcriber for HttpTranscriber {
    async fn transcribe(&self, audio: Bytes, mime: &str, language: Option<&str>, _diarize: bool) -> Result<Transcript, TranscribeError> {
        let part = reqwest::multipart::Part::bytes(audio.to_vec()).file_name("audio").mime_str(mime).map_err(|_| TranscribeError::Unreadable)?;
        let mut form = reqwest::multipart::Form::new().part("file", part).text("response_format", "verbose_json");
        if let Some(l) = language.filter(|l| *l != "auto") {
            form = form.text("language", l.to_string());
        }
        let mut rb = self.http.post(&self.url).multipart(form).timeout(Duration::from_secs(600));
        if let Some(t) = &self.token {
            rb = rb.bearer_auth(t);
        }
        let resp = rb.send().await.map_err(|_| TranscribeError::Busy)?;
        if resp.status().is_server_error() || resp.status().as_u16() == 429 {
            return Err(TranscribeError::Busy);
        }
        if !resp.status().is_success() {
            return Err(TranscribeError::Unreadable);
        }
        let v: Value = resp.json().await.map_err(|_| TranscribeError::Busy)?;
        let segments: Vec<Segment> = v["segments"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|s| Segment {
                start_ms: (s["start"].as_f64().unwrap_or(0.0) * 1000.0) as i64,
                end_ms: (s["end"].as_f64().unwrap_or(0.0) * 1000.0) as i64,
                text: s["text"].as_str().unwrap_or("").trim().to_string(),
                speaker: None,
                confidence: None,
            })
            .collect();
        if segments.iter().all(|s| s.text.is_empty()) {
            return Err(TranscribeError::NoSpeech);
        }
        let duration_ms = (v["duration"].as_f64().unwrap_or(0.0) * 1000.0) as i64;
        Ok(Transcript { language: v["language"].as_str().unwrap_or("auto").into(), duration_ms, segments })
    }

    async fn live_chunk(&self, chunk_index: u32, start_ms: i64, audio: &[u8], language: Option<&str>) -> Result<Vec<Segment>, TranscribeError> {
        let t = self.transcribe(Bytes::copy_from_slice(audio), "audio/ogg", language, false).await?;
        let _ = chunk_index;
        Ok(t.segments.into_iter().map(|mut s| {
            s.start_ms += start_ms;
            s.end_ms += start_ms;
            s
        }).collect())
    }
}

/// Exécute une transcription (file `transcription`).
pub async fn run_job(st: &AppState, job: &Job) -> Result<Value, (String, bool)> {
    let sha = job.input["recording_sha512"].as_str().ok_or(("source_missing".to_string(), false))?.to_string();
    let user = job.user_id.ok_or(("source_missing".to_string(), false))?;
    let row: Option<(String, String)> = sqlx::query_as("select object_key, mime from assets where sha512 = $1 and state = 'available'").bind(&sha).fetch_optional(&st.db).await.ok().flatten();
    let (key, mime) = row.ok_or(("audio_unreadable".to_string(), false))?;
    let audio = st.store.get(&key).await.map_err(|_| ("busy".to_string(), true))?;
    let lang = job.input["language"].as_str();
    let t = match st.transcriber.transcribe(audio, &mime, lang, job.input["diarize"].as_bool().unwrap_or(true)).await {
        Ok(t) => t,
        Err(TranscribeError::NoSpeech) => return Err(("no_speech".into(), false)),
        Err(TranscribeError::Unreadable) => return Err(("audio_unreadable".into(), false)),
        Err(TranscribeError::Busy) => return Err(("busy".into(), true)),
    };
    if let Ok(ent) = crate::entitlements::load(st, user).await {
        let secs = (t.duration_ms / 1000).max(1);
        if crate::entitlements::consume(st, &ent, user, "transcription_seconds", secs).await.is_err() {
            return Err(("quota_exceeded".into(), false));
        }
    }
    Ok(serde_json::to_value(&t).unwrap_or_default())
}

#[derive(Deserialize)]
struct TranscriptionBody {
    recording_sha512: String,
    note_id: Uuid,
    language: Option<String>,
    #[serde(default = "yes")]
    diarize: bool,
}

fn yes() -> bool {
    true
}

async fn create(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<TranscriptionBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    let ent = crate::entitlements::require_ai(&st, user.user_id, "transcription").await?;
    require_note_role(&st.db, user.user_id, b.note_id, Role::Viewer).await?;
    if !crate::assets::can_read_asset(&st, user.user_id, &b.recording_sha512, Some(b.note_id)).await? {
        return Err(ApiError::not_found());
    }
    if let Some((left, resets)) = crate::entitlements::remaining(&st, &ent, user.user_id, "transcription_seconds").await? {
        if left <= 0 {
            return Err(ApiError::quota("transcription_seconds", resets));
        }
    }
    let id = crate::jobs::enqueue(
        &st,
        "transcription",
        "transcription",
        Some(user.user_id),
        json!({ "recording_sha512": b.recording_sha512, "note_id": b.note_id, "language": b.language, "diarize": b.diarize }),
    )
    .await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "job_id": id }))))
}

async fn get_one(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let row: Option<(String, Option<Value>, Option<Value>)> =
        sqlx::query_as("select state, result, error from jobs where job_id = $1 and user_id = $2 and queue = 'transcription'").bind(id).bind(user.user_id).fetch_optional(&st.db).await?;
    let (state, result, error) = row.ok_or_else(ApiError::not_found)?;
    let r = result.unwrap_or(json!({}));
    Ok(Json(json!({ "job_id": id, "state": state, "error": error, "segments": r["segments"].clone(), "language": r["language"].clone() })))
}

// ---------------------------------------------------------------- en direct

struct LiveCtx {
    session_id: Uuid,
    user: Uuid,
    note: Uuid,
    language: Option<String>,
}

/// Fenêtre maximale d'un morceau (ms).
pub const MAX_CHUNK_MS: i64 = 5_000;

async fn live_start(st: &AppState, user: Uuid, note: Uuid, recording_id: &str, language: Option<String>, resume: Option<Uuid>) -> ApiResult<LiveCtx> {
    let ent = crate::entitlements::require_ai(st, user, "live_transcription").await?;
    require_note_role(&st.db, user, note, Role::Viewer).await?;
    if let Some((left, resets)) = crate::entitlements::remaining(st, &ent, user, "live_transcription_seconds").await? {
        if left <= 0 {
            return Err(ApiError::quota("live_transcription_seconds", resets));
        }
    }
    let now = st.clock.now_ms();
    if let Some(s) = resume {
        let ok: bool = sqlx::query_scalar("select exists(select 1 from live_sessions where session_id = $1 and user_id = $2 and state = 'active')").bind(s).bind(user).fetch_one(&st.db).await?;
        if ok {
            return Ok(LiveCtx { session_id: s, user, note, language });
        }
    }
    let id = new_id();
    sqlx::query("insert into live_sessions (session_id, user_id, note_id, recording_id, language, state, created_at_ms, updated_at_ms) values ($1,$2,$3,$4,$5,'active',$6,$6)")
        .bind(id).bind(user).bind(note).bind(recording_id).bind(&language).bind(now).execute(&st.db).await?;
    Ok(LiveCtx { session_id: id, user, note, language })
}

/// Traite un morceau ; `None` s'il était déjà reçu (idempotence).
async fn live_chunk(st: &AppState, ctx: &LiveCtx, index: u32, start_ms: i64, audio: &[u8]) -> ApiResult<Option<Vec<Segment>>> {
    let r = sqlx::query("insert into live_chunks (session_id, chunk_index, start_ms, size_bytes) values ($1,$2,$3,$4) on conflict do nothing")
        .bind(ctx.session_id).bind(index as i32).bind(start_ms).bind(audio.len() as i32).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Ok(None);
    }
    let ent = crate::entitlements::load(st, ctx.user).await?;
    let secs = ((audio.len() as i64 * 1000 / 8000) / 1000).max(1);
    crate::entitlements::consume(st, &ent, ctx.user, "live_transcription_seconds", secs).await?;
    let segs = st.transcriber.live_chunk(index, start_ms, audio, ctx.language.as_deref()).await.map_err(|_| ApiError::unavailable("busy"))?;
    sqlx::query("update live_sessions set segments = segments || $2, updated_at_ms = $3 where session_id = $1")
        .bind(ctx.session_id).bind(serde_json::to_value(&segs).unwrap_or_default()).bind(st.clock.now_ms()).execute(&st.db).await?;
    Ok(Some(segs))
}

async fn live_finish(st: &AppState, ctx: &LiveCtx) -> ApiResult<Value> {
    let segs: Value = sqlx::query_scalar("update live_sessions set state = 'finished', updated_at_ms = $2 where session_id = $1 returning segments")
        .bind(ctx.session_id).bind(st.clock.now_ms()).fetch_one(&st.db).await?;
    // Enregistrée comme résultat de tâche (visible par l'IA, la recherche, le connecteur MCP).
    let now = st.clock.now_ms();
    let result = json!({ "language": ctx.language.clone().unwrap_or_else(|| "auto".into()), "segments": segs, "live_session_id": ctx.session_id });
    sqlx::query("insert into jobs (job_id, queue, kind, user_id, state, input, result, run_after_ms, created_at_ms, updated_at_ms) values ($1,'transcription','live',$2,'succeeded',$3,$4,$5,$5,$5)")
        .bind(new_id()).bind(ctx.user).bind(json!({ "note_id": ctx.note, "live": true })).bind(&result).bind(now).execute(&st.db).await?;
    Ok(result)
}

async fn live_ws(State(st): State<AppState>, ws: WebSocketUpgrade) -> Response {
    ws.max_message_size(2 << 20).on_upgrade(move |socket| live_run(st, socket))
}

async fn live_run(st: AppState, socket: WebSocket) {
    let (mut tx, mut rx) = socket.split();
    let send = |v: Value| WsMessage::Text(v.to_string().into());
    // start
    let start = match tokio::time::timeout(Duration::from_secs(10), rx.next()).await {
        Ok(Some(Ok(WsMessage::Text(t)))) => serde_json::from_str::<Value>(&t).unwrap_or_default(),
        _ => return,
    };
    let token = start["access_token"].as_str().unwrap_or("");
    let auth = match crate::auth::authenticate(&st, token).await {
        Ok(a) => a,
        Err(_) => {
            let _ = tx.send(send(json!({ "type": "stopped", "reason": "server_error", "error": "unauthenticated" }))).await;
            return;
        }
    };
    let note: Option<Uuid> = start["note_id"].as_str().and_then(|s| s.parse().ok());
    let resume: Option<Uuid> = start["session_id"].as_str().and_then(|s| s.parse().ok());
    let ctx = match note {
        Some(n) => live_start(&st, auth.user_id, n, start["recording_id"].as_str().unwrap_or(""), start["language"].as_str().map(String::from), resume).await,
        None => Err(ApiError::invalid("note_id")),
    };
    let ctx = match ctx {
        Ok(c) => c,
        Err(e) => {
            let reason = match e.code {
                "quota_exceeded" => "quota_exceeded",
                "ai_disabled" | "capability_required" => "ai_disabled",
                _ => "server_error",
            };
            let _ = tx.send(send(json!({ "type": "stopped", "reason": reason }))).await;
            return;
        }
    };
    let _ = tx.send(send(json!({ "type": "started", "session_id": ctx.session_id, "max_chunk_ms": MAX_CHUNK_MS }))).await;
    while let Some(Ok(m)) = rx.next().await {
        match m {
            WsMessage::Binary(b) => {
                // En-tête : chunk_index u32 LE, start_ms i64 LE, puis l'audio.
                if b.len() < 12 {
                    continue;
                }
                let index = u32::from_le_bytes(b[0..4].try_into().expect("4 octets"));
                let start_ms = i64::from_le_bytes(b[4..12].try_into().expect("8 octets"));
                match live_chunk(&st, &ctx, index, start_ms, &b[12..]).await {
                    Ok(segs) => {
                        let _ = tx.send(send(json!({ "type": "chunk_ack", "chunk_index": index }))).await;
                        for (i, s) in segs.unwrap_or_default().into_iter().enumerate() {
                            let sid = format!("{index}-{i}");
                            let _ = tx.send(send(json!({ "type": "partial", "segment_id": sid, "start_ms": s.start_ms, "text": s.text }))).await;
                            let _ = tx.send(send(json!({ "type": "final", "segment_id": sid, "start_ms": s.start_ms, "end_ms": s.end_ms, "text": s.text, "speaker": s.speaker }))).await;
                        }
                    }
                    Err(e) => {
                        let reason = if e.code == "quota_exceeded" { "quota_exceeded" } else { "server_error" };
                        let _ = tx.send(send(json!({ "type": "stopped", "reason": reason }))).await;
                        return;
                    }
                }
            }
            WsMessage::Text(t) => {
                let v: Value = serde_json::from_str(&t).unwrap_or_default();
                if v["type"] == "finish" {
                    let r = live_finish(&st, &ctx).await.unwrap_or_default();
                    let _ = tx.send(send(json!({ "type": "finished", "transcript": r }))).await;
                    return;
                }
            }
            WsMessage::Close(_) => return,
            _ => {}
        }
    }
}

async fn http_chunk(State(st): State<AppState>, user: AuthUser, Path((sid, index)): Path<(Uuid, u32)>, headers: axum::http::HeaderMap, body: Bytes) -> ApiResult<Json<Value>> {
    let row: Option<(Uuid, Option<String>)> = sqlx::query_as("select note_id, language from live_sessions where session_id = $1 and user_id = $2 and state = 'active'")
        .bind(sid).bind(user.user_id).fetch_optional(&st.db).await?;
    let (note, language) = row.ok_or_else(ApiError::not_found)?;
    let start_ms: i64 = headers.get("dowze-note-start-ms").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).unwrap_or(0);
    let ctx = LiveCtx { session_id: sid, user: user.user_id, note, language };
    let segs = live_chunk(&st, &ctx, index, start_ms, &body).await?;
    Ok(Json(json!({ "chunk_index": index, "duplicate": segs.is_none(), "segments": segs.unwrap_or_default() })))
}

#[derive(Deserialize)]
struct LiveStartBody {
    note_id: Uuid,
    recording_id: String,
    language: Option<String>,
}

async fn http_start(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<LiveStartBody>) -> ApiResult<Json<Value>> {
    let ctx = live_start(&st, user.user_id, b.note_id, &b.recording_id, b.language, None).await?;
    Ok(Json(json!({ "session_id": ctx.session_id, "max_chunk_ms": MAX_CHUNK_MS })))
}

async fn http_finish(State(st): State<AppState>, user: AuthUser, Path(sid): Path<Uuid>) -> ApiResult<Json<Value>> {
    let row: Option<(Uuid, Option<String>)> = sqlx::query_as("select note_id, language from live_sessions where session_id = $1 and user_id = $2").bind(sid).bind(user.user_id).fetch_optional(&st.db).await?;
    let (note, language) = row.ok_or_else(ApiError::not_found)?;
    Ok(Json(live_finish(&st, &LiveCtx { session_id: sid, user: user.user_id, note, language }).await?))
}

// ---------------------------------------------------------------- écriture manuscrite (§15)

/// Candidat de reconnaissance.
#[derive(Clone, Debug, Serialize)]
pub struct Candidate {
    /// Texte (mode texte).
    pub text: Option<String>,
    /// LaTeX (mode maths).
    pub latex: Option<String>,
    /// Score.
    pub score: f32,
    /// Boîte englobante `[x, y, w, h]`.
    pub bbox: [f32; 4],
}

/// Moteur de reconnaissance d'écriture côté serveur (la voie principale reste locale).
#[async_trait]
pub trait HandwritingRecognizer: Send + Sync + 'static {
    /// Reconnaît des traits encodés (chemins Dowze Note, codec `nb_model::path`).
    async fn recognize(&self, language: &str, strokes: &[Vec<u8>], math: bool) -> anyhow::Result<Vec<Candidate>>;
}

/// Moteur de démonstration : renvoie un candidat vide de score nul (aucun moteur embarqué).
pub struct NullRecognizer;

#[async_trait]
impl HandwritingRecognizer for NullRecognizer {
    async fn recognize(&self, _language: &str, strokes: &[Vec<u8>], math: bool) -> anyhow::Result<Vec<Candidate>> {
        let c = Candidate { text: (!math).then(String::new), latex: math.then(String::new), score: 0.0, bbox: [0.0; 4] };
        Ok(if strokes.is_empty() { vec![] } else { vec![c] })
    }
}

#[derive(Deserialize)]
struct RecognizeBody {
    language: String,
    strokes: Vec<String>,
    mode: String,
}

async fn recognize(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<RecognizeBody>) -> ApiResult<Json<Value>> {
    let math = b.mode == "math";
    crate::entitlements::require(&st, user.user_id, if math { "math_convert" } else { "handwriting_convert" }).await?;
    let strokes: Vec<Vec<u8>> = b.strokes.iter().filter_map(|s| crate::util::unb64(s)).collect();
    if strokes.len() != b.strokes.len() || strokes.len() > 5_000 {
        return Err(ApiError::invalid("traits en base64url, 5 000 au plus"));
    }
    let c = st.handwriting.recognize(&b.language, &strokes, math).await.map_err(|e| ApiError::unavailable(e.to_string()))?;
    Ok(Json(json!({ "candidates": c })))
}

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/transcriptions", post(create))
        .route("/v1/transcriptions/{id}", get(get_one))
        .route("/v1/live-transcription", get(live_ws).post(http_start))
        .route("/v1/live-transcription/{sid}/chunks/{index}", put(http_chunk).layer(axum::extract::DefaultBodyLimit::max(2 << 20)))
        .route("/v1/live-transcription/{sid}/finish", post(http_finish))
        .route("/v1/handwriting/recognize", post(recognize))
}

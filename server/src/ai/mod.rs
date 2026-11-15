//! IA (§13) : tâches Learn avec file et flux SSE ([`learn`]), étude (§13.2), chat avec
//! outils soumis à approbation ([`chat`]), fournisseurs de modèle ([`provider`]).
//! Le connecteur MCP est dans [`crate::mcp`].

pub mod chat;
pub mod learn;
pub mod provider;
pub mod reports;

use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use uuid::Uuid;

pub use provider::{AiError, AiEvent, AiProvider, AiRequest, AiResponse, AnthropicProvider, MockProvider, MockReply, Tier, ToolSpec};

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::library::require_note_role;
use crate::util::{new_id, JsonBody, Role};
use crate::AppState;

// ---------------------------------------------------------------- tâches (§13.1)

#[derive(Deserialize)]
struct JobBody {
    kind: String,
    sources: Vec<Value>,
    language: Option<String>,
    #[serde(default)]
    options: Value,
}

async fn create_job(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<JobBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    if !learn::KINDS.contains(&b.kind.as_str()) {
        return Err(ApiError::invalid("kind inconnu"));
    }
    if b.kind == "youtube_import" {
        return crate::youtube::create(&st, user, b.sources, b.language, b.options).await;
    }
    let (cap, counter, _, _) = learn::kind_rules(&b.kind);
    let ent = crate::entitlements::require_ai(&st, user.user_id, cap).await?;
    let mut note: Option<Uuid> = None;
    let mut can_write = false;
    for s in &b.sources {
        if let Some(n) = s["ref"].as_str().and_then(|r| r.parse::<Uuid>().ok()) {
            let role = require_note_role(&st.db, user.user_id, n, Role::Viewer).await?;
            can_write = role.can_write();
            note = Some(n);
        }
    }
    if b.sources.is_empty() {
        return Err(ApiError::invalid("sources vides"));
    }
    crate::entitlements::consume(&st, &ent, user.user_id, counter, 1).await?;
    // Une tâche plus récente du même type sur la même note remplace la précédente.
    if let Some(n) = note {
        let old: Vec<Uuid> = sqlx::query_scalar(
            "update jobs set state = 'cancelled', error = '{\"code\":\"superseded\",\"retryable\":false}', updated_at_ms = $4
             where user_id = $1 and kind = $2 and input->>'note_id' = $3 and queue = 'ai' and state in ('queued', 'running') returning job_id",
        )
        .bind(user.user_id)
        .bind(&b.kind)
        .bind(n.to_string())
        .bind(st.clock.now_ms())
        .fetch_all(&st.db)
        .await?;
        for o in old {
            crate::jobs::add_event(&st, o, "error", json!({ "code": "superseded", "retryable": false })).await?;
        }
    }
    // Les cartes et les notes complétées s'ajoutent à la note si l'utilisateur peut l'éditer.
    let add_default = b.kind == "flashcards";
    let add_to_note = can_write && b.options["add_to_note"].as_bool().unwrap_or(add_default);
    let input = json!({ "sources": b.sources, "language": b.language, "options": b.options, "note_id": note, "add_to_note": add_to_note });
    let id = crate::jobs::enqueue(&st, "ai", &b.kind, Some(user.user_id), input).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "job_id": id, "state": "queued" }))))
}

async fn get_job(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let row: Option<(String, String, Option<f32>, Option<Value>, Option<Value>)> =
        sqlx::query_as("select kind, state, progress, result, error from jobs where job_id = $1 and user_id = $2").bind(id).bind(user.user_id).fetch_optional(&st.db).await?;
    let (kind, state, progress, result, error) = row.ok_or_else(ApiError::not_found)?;
    Ok(Json(json!({ "job_id": id, "kind": kind, "state": state, "progress": progress, "result": result, "error": error })))
}

async fn cancel_job(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    let r = sqlx::query("update jobs set state = 'cancelled', updated_at_ms = $3 where job_id = $1 and user_id = $2 and state in ('queued', 'running')")
        .bind(id)
        .bind(user.user_id)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    if r.rows_affected() > 0 {
        crate::jobs::add_event(&st, id, "state", json!({ "state": "cancelled" })).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Flux SSE des événements d'une tâche, avec reprise `Last-Event-ID`.
pub async fn job_events_sse(st: AppState, id: Uuid, last: i32) -> Response {
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(64);
    tokio::spawn(async move {
        let mut jobs_rx = st.bus.dispatcher().subscribe_jobs();
        let mut cursor = last;
        loop {
            let rows: Vec<(i32, String, Value)> = sqlx::query_as("select seq, type, data from job_events where job_id = $1 and seq > $2 order by seq")
                .bind(id)
                .bind(cursor)
                .fetch_all(&st.db)
                .await
                .unwrap_or_default();
            let mut done = false;
            for (seq, ty, data) in rows {
                cursor = seq;
                if ty == "state" && matches!(data["state"].as_str(), Some("succeeded" | "failed" | "cancelled")) {
                    done = true;
                }
                if tx.send(Ok(Event::default().id(seq.to_string()).event(ty).data(data.to_string()))).await.is_err() {
                    return;
                }
            }
            if done {
                return;
            }
            let wait = async {
                loop {
                    match jobs_rx.recv().await {
                        Ok(j) if j == id => return,
                        Ok(_) => continue,
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => return,
                        Err(_) => futures::future::pending::<()>().await,
                    }
                }
            };
            let _ = tokio::time::timeout(Duration::from_secs(2), wait).await;
            if tx.is_closed() {
                return;
            }
        }
    });
    Sse::new(ReceiverStream::new(rx)).keep_alive(KeepAlive::default()).into_response()
}

fn last_event_id(h: &HeaderMap) -> i32 {
    h.get("last-event-id").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).unwrap_or(0)
}

async fn job_events(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, headers: HeaderMap) -> ApiResult<Response> {
    let ok: bool = sqlx::query_scalar("select exists(select 1 from jobs where job_id = $1 and user_id = $2)").bind(id).bind(user.user_id).fetch_one(&st.db).await?;
    if !ok {
        return Err(ApiError::not_found());
    }
    Ok(job_events_sse(st, id, last_event_id(&headers)).await)
}

/// Exécute une tâche de la file `ai`.
pub async fn run_job(st: &AppState, job: &crate::jobs::Job) -> Result<Value, (String, bool)> {
    learn::run_job(st, job).await
}

// ---------------------------------------------------------------- étude

async fn study_note(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_note_role(&st.db, user.user_id, id, Role::Viewer).await?;
    let rows: Vec<(Uuid, String, Option<Value>, i64)> = sqlx::query_as(
        "select distinct on (kind) job_id, kind, result, updated_at_ms from jobs where queue = 'ai' and user_id = $1 and input->>'note_id' = $2 and state = 'succeeded'
         order by kind, updated_at_ms desc",
    )
    .bind(user.user_id)
    .bind(id.to_string())
    .fetch_all(&st.db)
    .await?;
    let mut out = json!({ "note_id": id });
    for (job, kind, result, at) in rows {
        out[kind] = json!({ "job_id": job, "result": result, "updated_at_ms": at });
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
struct SessionBody {
    note_id: Uuid,
    mode: String,
}

const MODES: &[&str] = &["exam", "practice_choice", "practice_cards", "practice_blanks", "practice_match", "practice_true_false", "spaced_cards"];

async fn create_session(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<SessionBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_note_role(&st.db, user.user_id, b.note_id, Role::Viewer).await?;
    if !MODES.contains(&b.mode.as_str()) {
        return Err(ApiError::invalid("mode"));
    }
    let id = new_id();
    let now = st.clock.now_ms();
    sqlx::query("insert into study_sessions (session_id, user_id, note_id, mode, state, created_at_ms, updated_at_ms) values ($1,$2,$3,$4,'active',$5,$5)")
        .bind(id).bind(user.user_id).bind(b.note_id).bind(&b.mode).bind(now).execute(&st.db).await?;
    Ok((StatusCode::CREATED, Json(json!({ "session_id": id, "state": "active" }))))
}

#[derive(Deserialize)]
struct AnswersBody {
    #[serde(default)]
    answers: Vec<Value>,
    state: Option<String>,
}

async fn patch_session(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<AnswersBody>) -> ApiResult<Json<Value>> {
    for a in &b.answers {
        if !matches!(a["outcome"].as_str(), Some("correct" | "incorrect" | "skipped" | "flagged")) || a["question_id"].as_str().is_none() {
            return Err(ApiError::invalid("réponse : question_id et outcome ∈ correct|incorrect|skipped|flagged"));
        }
    }
    let now = st.clock.now_ms();
    let stamped: Vec<Value> = b.answers.into_iter().map(|mut a| {
        a["at_ms"] = json!(now);
        a
    }).collect();
    let row: Option<(Value, String)> = sqlx::query_as(
        "update study_sessions set answers = answers || $3, state = coalesce($4, state), updated_at_ms = $5 where session_id = $1 and user_id = $2 returning answers, state",
    )
    .bind(id)
    .bind(user.user_id)
    .bind(Value::Array(stamped))
    .bind(b.state.filter(|s| s == "done" || s == "active"))
    .bind(now)
    .fetch_optional(&st.db)
    .await?;
    let (answers, state) = row.ok_or_else(ApiError::not_found)?;
    let n = answers.as_array().map(Vec::len).unwrap_or(0);
    let correct = answers.as_array().map(|a| a.iter().filter(|x| x["outcome"] == "correct").count()).unwrap_or(0);
    Ok(Json(json!({ "session_id": id, "state": state, "answered": n, "correct": correct })))
}

#[derive(Deserialize)]
struct SessionsQuery {
    note_id: Option<Uuid>,
    state: Option<String>,
}

async fn list_sessions(State(st): State<AppState>, user: AuthUser, Query(q): Query<SessionsQuery>) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, Uuid, String, String, Value, i64)> = sqlx::query_as(
        "select session_id, note_id, mode, state, answers, updated_at_ms from study_sessions where user_id = $1 and ($2::uuid is null or note_id = $2) and ($3::text is null or state = $3) order by updated_at_ms desc limit 200",
    )
    .bind(user.user_id).bind(q.note_id).bind(q.state).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "session_id": r.0, "note_id": r.1, "mode": r.2, "state": r.3, "answered": r.4.as_array().map(Vec::len), "updated_at_ms": r.5 })).collect::<Vec<_>>() })))
}

#[derive(Deserialize)]
struct ExplainBody {
    question: String,
    answer: Option<String>,
    correct_answer: Option<String>,
    language: Option<String>,
}

async fn explain(State(st): State<AppState>, user: AuthUser, Path(qid): Path<String>, JsonBody(b): JsonBody<ExplainBody>) -> ApiResult<Json<Value>> {
    let ent = crate::entitlements::require_ai(&st, user.user_id, "ai_study").await?;
    crate::entitlements::consume(&st, &ent, user.user_id, "ai_actions", 1).await?;
    let req = AiRequest::simple(
        "explain",
        Tier::Cheap,
        format!("Tu expliques brièvement pourquoi une réponse de quiz est juste ou fausse. Réponds en {}.", b.language.as_deref().unwrap_or("français")),
        format!("Question : {}\nRéponse donnée : {}\nBonne réponse : {}", b.question, b.answer.unwrap_or_default(), b.correct_answer.unwrap_or_default()),
        800,
    );
    let text = st.ai.complete(req, None).await.map_err(|_| ApiError::unavailable("model_error"))?.text();
    Ok(Json(json!({ "question_id": qid, "explanation": text })))
}

#[derive(Deserialize)]
struct ImportBody {
    note_id: Uuid,
    cards: Vec<Value>,
    deck_name: Option<String>,
}

async fn import_cards(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ImportBody>) -> ApiResult<Json<Value>> {
    let role = require_note_role(&st.db, user.user_id, b.note_id, Role::Viewer).await?;
    let cards: Vec<Value> = b.cards.into_iter().filter(|c| c["term"].is_string() && c["definition"].is_string()).collect();
    if cards.is_empty() {
        return Err(ApiError::invalid("cartes {term, definition} attendues"));
    }
    let ent = crate::entitlements::load(&st, user.user_id).await?;
    crate::entitlements::consume(&st, &ent, user.user_id, "flashcard_imports", cards.len() as i64).await?;
    let now = st.clock.now_ms();
    let id = new_id();
    sqlx::query("insert into jobs (job_id, queue, kind, user_id, state, input, result, run_after_ms, created_at_ms, updated_at_ms) values ($1,'ai','flashcards',$2,'succeeded',$3,$4,$5,$5,$5)")
        .bind(id).bind(user.user_id).bind(json!({ "note_id": b.note_id, "imported": true })).bind(json!({ "cards": cards })).bind(now)
        .execute(&st.db).await?;
    // Paquet d'étude de la note (provenance « importée »), comme l'import local de nb-app.
    let deck = if role.can_write() {
        let pairs = cards.iter().map(|c| (c["term"].as_str().unwrap_or("").to_string(), c["definition"].as_str().unwrap_or("").to_string())).collect();
        Some(learn::add_deck(&st, b.note_id, b.deck_name.unwrap_or_else(|| "Cartes importées".into()), None, nb_model::study::CardOrigin::Imported, pairs).await?)
    } else {
        None
    };
    Ok(Json(json!({ "job_id": id, "imported": cards.len(), "deck_id": deck })))
}

async fn due(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    // Répétition espacée simple (boîtes de Leitner) : intervalle 2^boîte jours, boîte remise à
    // zéro sur une erreur.
    let rows: Vec<(Uuid, Value)> = sqlx::query_as("select note_id, answers from study_sessions where user_id = $1 and mode = 'spaced_cards'").bind(user.user_id).fetch_all(&st.db).await?;
    let now = st.clock.now_ms();
    let mut per_note: std::collections::BTreeMap<Uuid, std::collections::HashMap<String, (i32, i64)>> = Default::default();
    for (note, answers) in rows {
        let m = per_note.entry(note).or_default();
        for a in answers.as_array().cloned().unwrap_or_default() {
            let q = a["question_id"].as_str().unwrap_or("").to_string();
            let at = a["at_ms"].as_i64().unwrap_or(0);
            let e = m.entry(q).or_insert((0, 0));
            if at >= e.1 {
                e.0 = if a["outcome"] == "correct" { e.0 + 1 } else { 0 };
                e.1 = at;
            }
        }
    }
    let items: Vec<Value> = per_note
        .into_iter()
        .map(|(note, cards)| {
            let due: Vec<&String> = cards.iter().filter(|(_, (b, at))| now >= at + (1i64 << (*b).min(8)) * 86_400_000 / 2).map(|(q, _)| q).collect();
            json!({ "note_id": note, "due": due.len(), "question_ids": due })
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}


/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/ai/jobs", post(create_job))
        .route("/v1/ai/jobs/{id}", get(get_job).delete(cancel_job))
        .route("/v1/ai/jobs/{id}/events", get(job_events))
        .route("/v1/study/notes/{id}", get(study_note))
        .route("/v1/study/sessions", post(create_session).get(list_sessions))
        .route("/v1/study/sessions/{id}", patch(patch_session))
        .route("/v1/study/questions/{id}/explain", post(explain))
        .route("/v1/study/imports", post(import_cards))
        .route("/v1/study/due", get(due))
        .merge(chat::router())
        .merge(reports::router())
}

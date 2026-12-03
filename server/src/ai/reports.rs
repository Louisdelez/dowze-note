//! Signalement d'une réponse de l'IA (règlement Google Play sur l'IA générative ; aussi utile à
//! la revue App Store).
//!
//! - `POST /v1/ai/reports` `{target: "chat", thread_id, turn_index, reason, comment?}` ou
//!   `{target: "job", job_id, reason, comment?}` → `201 {report_id}` ; un second signalement de
//!   la même réponse par le même compte rend `200 {report_id, already_reported: true}`.
//!   `reason` ∈ [`REASONS`] ; `comment` ≤ 1 000 caractères ; 20 signalements par 24 h et par
//!   compte (`429 rate_limited`). Un extrait de la réponse est conservé pour la modération.
//! - `GET /v1/ai/reports` : signalements du compte.
//! - Modération (jeton d'opérateur) : `GET /v1/operator/ai/reports?state=open&limit=100`,
//!   `PATCH /v1/operator/ai/reports/{id}` `{state: "reviewed" | "dismissed"}`.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::{new_id, JsonBody};
use crate::AppState;

/// Motifs acceptés.
pub const REASONS: [&str; 8] = ["inaccurate", "harmful", "offensive", "sexual", "self_harm", "privacy", "copyright", "other"];
/// Signalements par compte sur 24 h.
pub const DAILY_LIMIT: i64 = 20;
const EXCERPT_CHARS: usize = 4000;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/ai/reports", post(create).get(mine))
        .route("/v1/operator/ai/reports", get(list))
        .route("/v1/operator/ai/reports/{id}", patch(review))
}

/// Corps de `POST /v1/ai/reports`.
#[derive(Deserialize)]
pub struct ReportBody {
    /// `chat` ou `job`.
    pub target: String,
    /// Fil de discussion (`chat`).
    pub thread_id: Option<Uuid>,
    /// Tour de l'assistant (`chat`).
    pub turn_index: Option<i32>,
    /// Tâche Learn (`job`).
    pub job_id: Option<Uuid>,
    /// Motif.
    pub reason: String,
    /// Commentaire facultatif.
    pub comment: Option<String>,
}

/// Textes d'un contenu JSON (blocs `text`, chaînes), dans l'ordre, tronqués.
fn excerpt(v: &Value) -> String {
    fn walk(v: &Value, out: &mut String) {
        match v {
            Value::String(s) => {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(s);
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            Value::Object(o) => {
                if let Some(t) = o.get("text") {
                    walk(t, out);
                } else {
                    for (k, x) in o {
                        if !matches!(k.as_str(), "type" | "id" | "signature" | "tool_use_id") {
                            walk(x, out);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut s = String::new();
    walk(v, &mut s);
    s.chars().take(EXCERPT_CHARS).collect()
}

async fn create(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ReportBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    if !REASONS.contains(&b.reason.as_str()) {
        return Err(ApiError::invalid(format!("reason : {}", REASONS.join(", "))));
    }
    let comment = b.comment.as_deref().map(str::trim).filter(|c| !c.is_empty()).map(String::from);
    if comment.as_ref().is_some_and(|c| c.chars().count() > 1000) {
        return Err(ApiError::invalid("comment : 1 000 caractères au plus"));
    }
    let (kind, target, turn, content): (&str, Uuid, Option<i32>, Value) = match b.target.as_str() {
        "chat" => {
            let (thread, turn) = b.thread_id.zip(b.turn_index).ok_or_else(|| ApiError::invalid("thread_id et turn_index requis"))?;
            let c: Option<Value> = sqlx::query_scalar(
                "select t.content from chat_turns t join chat_threads h on h.thread_id = t.thread_id where t.thread_id = $1 and t.turn_index = $2 and h.user_id = $3 and t.role = 'assistant'",
            )
            .bind(thread)
            .bind(turn)
            .bind(user.user_id)
            .fetch_optional(&st.db)
            .await?;
            ("chat", thread, Some(turn), c.ok_or_else(ApiError::not_found)?)
        }
        "job" => {
            let job = b.job_id.ok_or_else(|| ApiError::invalid("job_id requis"))?;
            let c: Option<Option<Value>> = sqlx::query_scalar("select result from jobs where job_id = $1 and user_id = $2 and queue = 'ai'").bind(job).bind(user.user_id).fetch_optional(&st.db).await?;
            ("job", job, None, c.ok_or_else(ApiError::not_found)?.unwrap_or(Value::Null))
        }
        _ => return Err(ApiError::invalid("target : chat ou job")),
    };
    let existing: Option<Uuid> = sqlx::query_scalar("select report_id from ai_reports where user_id = $1 and target_kind = $2 and target_id = $3 and coalesce(turn_index, -1) = coalesce($4, -1)")
        .bind(user.user_id)
        .bind(kind)
        .bind(target)
        .bind(turn)
        .fetch_optional(&st.db)
        .await?;
    if let Some(id) = existing {
        return Ok((StatusCode::OK, Json(json!({ "report_id": id, "already_reported": true }))));
    }
    let now = st.clock.now_ms();
    let recent: i64 = sqlx::query_scalar("select count(*) from ai_reports where user_id = $1 and created_at_ms > $2").bind(user.user_id).bind(now - 86_400_000).fetch_one(&st.db).await?;
    if recent >= DAILY_LIMIT {
        return Err(ApiError::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited", "trop de signalements aujourd'hui").with_details(json!({ "limit": DAILY_LIMIT })));
    }
    let id = new_id();
    sqlx::query(
        "insert into ai_reports (report_id, user_id, target_kind, target_id, turn_index, reason, comment, excerpt, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7,$8,$9)
         on conflict do nothing",
    )
    .bind(id)
    .bind(user.user_id)
    .bind(kind)
    .bind(target)
    .bind(turn)
    .bind(&b.reason)
    .bind(comment)
    .bind(excerpt(&content))
    .bind(now)
    .execute(&st.db)
    .await?;
    metrics::counter!("dowze_note_ai_reports_total", "reason" => b.reason.clone()).increment(1);
    Ok((StatusCode::CREATED, Json(json!({ "report_id": id }))))
}

async fn mine(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<Value> = sqlx::query_scalar(
        "select jsonb_build_object('report_id', report_id, 'target', target_kind, 'target_id', target_id, 'turn_index', turn_index, 'reason', reason, 'comment', comment, 'state', state, 'created_at_ms', created_at_ms)
         from ai_reports where user_id = $1 order by created_at_ms desc limit 200",
    )
    .bind(user.user_id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows })))
}

/// Filtre de la liste de modération.
#[derive(Deserialize)]
pub struct ListQuery {
    /// `open` (défaut), `reviewed`, `dismissed`, `all`.
    pub state: Option<String>,
    /// 100 par défaut, 500 au plus.
    pub limit: Option<i64>,
}

async fn list(State(st): State<AppState>, headers: HeaderMap, Query(q): Query<ListQuery>) -> ApiResult<Json<Value>> {
    crate::compliance::require_operator(&st, &headers)?;
    let state = q.state.unwrap_or_else(|| "open".into());
    let rows: Vec<Value> = sqlx::query_scalar(
        "select jsonb_build_object('report_id', report_id, 'user_id', user_id, 'target', target_kind, 'target_id', target_id, 'turn_index', turn_index,
                'reason', reason, 'comment', comment, 'excerpt', excerpt, 'state', state, 'created_at_ms', created_at_ms, 'reviewed_at_ms', reviewed_at_ms)
         from ai_reports where ($1 = 'all' or state = $1) order by created_at_ms, report_id limit $2",
    )
    .bind(&state)
    .bind(q.limit.unwrap_or(100).clamp(1, 500))
    .fetch_all(&st.db)
    .await?;
    let counts: Vec<(String, i64)> = sqlx::query_as("select reason, count(*) from ai_reports where state = 'open' group by reason order by reason").fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows, "open_by_reason": counts.into_iter().collect::<std::collections::BTreeMap<_, _>>() })))
}

/// Corps de la décision de modération.
#[derive(Deserialize)]
pub struct ReviewBody {
    /// `reviewed` ou `dismissed`.
    pub state: String,
}

async fn review(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(b): Json<ReviewBody>) -> ApiResult<StatusCode> {
    crate::compliance::require_operator(&st, &headers)?;
    if !matches!(b.state.as_str(), "reviewed" | "dismissed") {
        return Err(ApiError::invalid("state : reviewed ou dismissed"));
    }
    let r = sqlx::query("update ai_reports set state = $2, reviewed_at_ms = $3 where report_id = $1").bind(id).bind(&b.state).bind(st.clock.now_ms()).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    #[test]
    fn excerpt_collects_text_blocks() {
        let v = serde_json::json!({ "blocks": [{ "type": "text", "text": "Bonjour" }, { "type": "tool_use", "id": "x", "input": { "q": "chimie" } }, { "type": "text", "text": "Fin" }] });
        assert_eq!(super::excerpt(&v), "Bonjour\nchimie\nFin");
    }
}

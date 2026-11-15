//! File de tâches dans PostgreSQL (`select … for update skip locked`) : IA, transcription,
//! export RGPD, export d'audit. Chaque tâche a un journal d'événements (`job_events`) relu par
//! les flux SSE avec reprise `Last-Event-ID`.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::Notify;
use uuid::Uuid;

use crate::bus::BusEvent;
use crate::error::ApiResult;
use crate::util::new_id;
use crate::AppState;

/// Files connues.
pub const QUEUES: &[&str] = &["ai", "transcription", "export", "convert"];

/// Réveil des travailleurs.
#[derive(Default)]
pub struct JobSignal {
    /// Notification.
    pub notify: Notify,
}

/// Tâche réclamée.
#[derive(Debug, Clone)]
pub struct Job {
    /// Identifiant.
    pub job_id: Uuid,
    /// File.
    pub queue: String,
    /// Type.
    pub kind: String,
    /// Utilisateur.
    pub user_id: Option<Uuid>,
    /// Entrée.
    pub input: Value,
    /// Tentatives.
    pub attempts: i32,
}

/// Met une tâche en file.
pub async fn enqueue(st: &AppState, queue: &str, kind: &str, user: Option<Uuid>, input: Value) -> ApiResult<Uuid> {
    let id = new_id();
    let now = st.clock.now_ms();
    sqlx::query("insert into jobs (job_id, queue, kind, user_id, state, input, run_after_ms, created_at_ms, updated_at_ms) values ($1,$2,$3,$4,'queued',$5,$6,$6,$6)")
        .bind(id)
        .bind(queue)
        .bind(kind)
        .bind(user)
        .bind(input)
        .bind(now)
        .execute(&st.db)
        .await?;
    add_event(st, id, "state", json!({ "state": "queued" })).await?;
    st.jobs.notify.notify_waiters();
    Ok(id)
}

/// Ajoute un événement et prévient les flux.
pub async fn add_event(st: &AppState, job: Uuid, ty: &str, data: Value) -> ApiResult<i32> {
    // Deux écrivains simultanés (travailleur et remplacement d'une tâche) peuvent calculer la même
    // séquence : la clé primaire refuse le second, qui recommence.
    let mut attempt = 0;
    let seq: i32 = loop {
        let r = sqlx::query_scalar(
            "insert into job_events (job_id, seq, type, data) values ($1, (select coalesce(max(seq), 0) + 1 from job_events where job_id = $1), $2, $3) returning seq",
        )
        .bind(job)
        .bind(ty)
        .bind(&data)
        .fetch_one(&st.db)
        .await;
        match r {
            Ok(seq) => break seq,
            Err(sqlx::Error::Database(e)) if e.is_unique_violation() && attempt < 5 => attempt += 1,
            Err(e) => return Err(e.into()),
        }
    };
    st.bus.publish(BusEvent::Job { job_id: job }).await;
    Ok(seq)
}

/// Termine une tâche.
pub async fn finish(st: &AppState, job: Uuid, result: Result<Value, (String, bool)>) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let state: Option<String> = sqlx::query_scalar("select state from jobs where job_id = $1").bind(job).fetch_optional(&st.db).await?;
    if state.as_deref() == Some("cancelled") {
        return Ok(());
    }
    match result {
        Ok(v) => {
            sqlx::query("update jobs set state = 'succeeded', result = $2, progress = 1, updated_at_ms = $3, locked_by = null where job_id = $1")
                .bind(job).bind(&v).bind(now).execute(&st.db).await?;
            add_event(st, job, "result", v).await?;
            add_event(st, job, "state", json!({ "state": "succeeded" })).await?;
        }
        Err((code, retryable)) => {
            let err = json!({ "code": code, "retryable": retryable });
            sqlx::query("update jobs set state = 'failed', error = $2, updated_at_ms = $3, locked_by = null where job_id = $1")
                .bind(job).bind(&err).bind(now).execute(&st.db).await?;
            add_event(st, job, "error", err).await?;
            add_event(st, job, "state", json!({ "state": "failed" })).await?;
        }
    }
    Ok(())
}

/// Tâche annulée ?
pub async fn cancelled(st: &AppState, job: Uuid) -> bool {
    sqlx::query_scalar::<_, String>("select state from jobs where job_id = $1").bind(job).fetch_optional(&st.db).await.ok().flatten().as_deref() == Some("cancelled")
}

async fn claim(st: &AppState, queue: &str, worker: &str) -> sqlx::Result<Option<Job>> {
    let now = st.clock.now_ms();
    let row: Option<(Uuid, String, String, Option<Uuid>, Value, i32)> = sqlx::query_as(
        "update jobs set state = 'running', locked_by = $2, locked_at_ms = $3, attempts = attempts + 1, updated_at_ms = $3
         where job_id = (select job_id from jobs where queue = $1 and state = 'queued' and run_after_ms <= $3 order by created_at_ms for update skip locked limit 1)
         returning job_id, queue, kind, user_id, input, attempts",
    )
    .bind(queue)
    .bind(worker)
    .bind(now)
    .fetch_optional(&st.db)
    .await?;
    Ok(row.map(|(job_id, queue, kind, user_id, input, attempts)| Job { job_id, queue, kind, user_id, input, attempts }))
}

async fn run_one(st: &AppState, job: Job) {
    let id = job.job_id;
    let _ = add_event(st, id, "state", json!({ "state": "running" })).await;
    let r = match job.queue.as_str() {
        "ai" => crate::ai::run_job(st, &job).await,
        "transcription" => crate::transcription::run_job(st, &job).await,
        "export" if job.kind == "audit_csv" => crate::orgs::run_audit_export(st, &job).await,
        "export" => crate::account::run_export(st, &job).await,
        "convert" => crate::convert::run_job(st, &job).await,
        _ => Err(("unknown_queue".to_string(), false)),
    };
    // Erreur réessayable : remise en file avec délai (3 tentatives au plus).
    if let Err((code, true)) = &r {
        if job.attempts < 3 {
            let delay = 2_000i64 * (1 << job.attempts.min(6));
            let _ = sqlx::query("update jobs set state = 'queued', run_after_ms = $2, locked_by = null where job_id = $1 and state = 'running'")
                .bind(id)
                .bind(st.clock.now_ms() + delay)
                .execute(&st.db)
                .await;
            let _ = add_event(st, id, "state", json!({ "state": "queued", "retry_in_ms": delay, "last_error": code })).await;
            return;
        }
    }
    if let Err(e) = finish(st, id, r).await {
        tracing::error!(job = %id, error = %e, "fin de tâche impossible");
    }
}

/// Lance les travailleurs de chaque file.
pub fn spawn_workers(st: &AppState) {
    for queue in QUEUES {
        for i in 0..st.cfg.job_workers.max(1) {
            let st = st.clone();
            let worker = format!("{}-{queue}-{i}", std::process::id());
            tokio::spawn(async move {
                let signal: Arc<crate::AppInner> = st.clone();
                loop {
                    match claim(&st, queue, &worker).await {
                        Ok(Some(job)) => run_one(&st, job).await,
                        Ok(None) => {
                            let _ = tokio::time::timeout(Duration::from_millis(500), signal.jobs.notify.notified()).await;
                        }
                        Err(e) => {
                            tracing::warn!(error = %e, "réclamation de tâche impossible");
                            tokio::time::sleep(Duration::from_secs(1)).await;
                        }
                    }
                    if st.draining.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                }
            });
        }
    }
}

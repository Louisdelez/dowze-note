//! Couches transverses : en-tête `Dowze-Note-Client` et version minimale (§1.2), limitation de
//! débit par utilisateur et groupe de routes (§1.5), idempotence des `POST` (§1.3).

use std::net::SocketAddr;
use std::time::Instant;

use axum::body::{to_bytes, Body};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use dashmap::DashMap;
use serde_json::json;
use uuid::Uuid;

use crate::error::ApiError;
use crate::AppState;

const EXEMPT: &[&str] = &[
    "/v1/auth/federated/",
    "/v1/oauth/authorize",
    "/v1/auth/magic-link/callback",
    "/v1/blobs/",
    "/v1/billing/webhooks/",
    "/v1/links/",
    "/v1/sync",
    "/v1/live-transcription",
    "/v1/mcp",
    "/v1/calendar/connections/",
    "/v1/calendar/webhooks/",
    "/v1/auth/sso/",
    "/v1/operator/",
];

fn parse_version(v: &str) -> Vec<u64> {
    v.split(['.', '-', '+']).map_while(|p| p.parse().ok()).collect()
}

/// Version minimale exigée si le client est trop ancien.
pub fn client_outdated(st: &AppState, client: &str) -> Option<String> {
    let (platform, rest) = client.split_once('/')?;
    let version = rest.split_whitespace().next()?;
    let min = st.cfg.min_client_versions.get(platform)?;
    (parse_version(version) < parse_version(min)).then(|| min.clone())
}

/// Vérifie `Dowze-Note-Client`.
pub async fn client_header(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path();
    if path.starts_with("/v1/") && st.cfg.require_client_header && !EXEMPT.iter().any(|p| path.starts_with(p)) {
        let Some(client) = req.headers().get("dowze-note-client").and_then(|v| v.to_str().ok()) else {
            return ApiError::invalid("en-tête Dowze-Note-Client obligatoire").into_response();
        };
        if let Some(min) = client_outdated(&st, client) {
            return (
                StatusCode::UPGRADE_REQUIRED,
                axum::Json(json!({ "error": { "code": "client_outdated", "message": "client trop ancien", "retryable": false,
                    "details": { "min_version": min, "download_url": format!("{}/download", st.cfg.public_url), "mandatory": true } } })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

/// Seau de jetons.
#[derive(Default)]
pub struct RateLimiter {
    buckets: DashMap<(String, &'static str), (f64, Instant)>,
}

impl RateLimiter {
    /// Prend un jeton : `Ok(restant)` ou `Err(délai en ms)`.
    pub fn take(&self, key: String, group: &'static str, per_minute: u32) -> Result<u32, u64> {
        let cap = per_minute.max(1) as f64;
        let rate = cap / 60_000.0;
        let now = Instant::now();
        let mut e = self.buckets.entry((key, group)).or_insert((cap, now));
        let (tokens, last) = *e;
        let tokens = (tokens + now.duration_since(last).as_millis() as f64 * rate).min(cap);
        if tokens >= 1.0 {
            *e = (tokens - 1.0, now);
            Ok((tokens - 1.0) as u32)
        } else {
            *e = (tokens, now);
            Err(((1.0 - tokens) / rate).ceil() as u64)
        }
    }

    /// Oublie les seaux pleins depuis longtemps.
    pub fn sweep(&self) {
        let now = Instant::now();
        self.buckets.retain(|_, (_, last)| now.duration_since(*last).as_secs() < 600);
    }
}

fn group_of(path: &str) -> &'static str {
    const GROUPS: &[&str] = &[
        "auth", "oauth", "me", "devices", "library", "notes", "assets", "links", "workspaces", "search", "ai", "study", "chat", "transcriptions",
        "handwriting", "calendar", "billing", "orgs", "templates", "gallery", "support", "telemetry", "releases", "users", "shared-with-me",
    ];
    let seg = path.trim_start_matches("/v1/").split('/').next().unwrap_or("");
    GROUPS.iter().find(|g| **g == seg).copied().unwrap_or("other")
}

fn caller_key(st: &AppState, req: &Request) -> String {
    if let Some(t) = req.headers().get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")) {
        if let Some(c) = crate::auth::parse_access_token(&st.cfg.signing_secret, t) {
            return format!("u:{}", c.user_id);
        }
    }
    let fwd = req.headers().get("x-forwarded-for").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map(|s| s.trim().to_string());
    let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip().to_string());
    format!("ip:{}", fwd.or(peer).unwrap_or_default())
}

/// Limitation de débit (§1.5).
pub async fn rate_limit(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    if !path.starts_with("/v1/") || path == "/v1/sync" {
        return next.run(req).await;
    }
    let group = group_of(&path);
    let strict = matches!(path.as_str(), "/v1/auth/login" | "/v1/auth/register" | "/v1/auth/magic-link" | "/v1/auth/password/reset");
    let limit = if strict { (st.cfg.rate_limit_per_minute / 20).max(5) } else { st.cfg.rate_limit_per_minute };
    let key = caller_key(&st, &req);
    match st.rate.take(key, if strict { "auth-strict" } else { group }, limit) {
        Ok(remaining) => {
            let mut r = next.run(req).await;
            let h = r.headers_mut();
            h.insert("ratelimit-limit", HeaderValue::from(limit));
            h.insert("ratelimit-remaining", HeaderValue::from(remaining));
            h.insert("ratelimit-reset", HeaderValue::from(60u32));
            r
        }
        Err(ms) => {
            metrics::counter!("dowze_note_rate_limited_total").increment(1);
            let mut r = ApiError::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited", "trop de requêtes").retry_after(ms).into_response();
            r.headers_mut().insert("ratelimit-limit", HeaderValue::from(limit));
            r.headers_mut().insert("ratelimit-remaining", HeaderValue::from(0u32));
            r.headers_mut().insert("ratelimit-reset", HeaderValue::from(ms.div_ceil(1000)));
            r
        }
    }
}

/// Idempotence des `POST` (§1.3) : réponse rejouée 24 h par (utilisateur, clé).
pub async fn idempotency(State(st): State<AppState>, req: Request, next: Next) -> Response {
    if req.method() != Method::POST {
        return next.run(req).await;
    }
    let Some(key) = req.headers().get("idempotency-key").and_then(|v| v.to_str().ok()).map(String::from) else {
        return next.run(req).await;
    };
    let Some(user) = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .and_then(|t| crate::auth::parse_access_token(&st.cfg.signing_secret, t))
        .map(|c| c.user_id)
    else {
        return next.run(req).await;
    };
    let path = req.uri().path().to_string();
    let prior: Option<(String, i32, Option<String>, Vec<u8>)> = sqlx::query_as(
        "select path, status, content_type, body from idempotency_keys where user_id = $1 and key = $2 and created_at_ms > $3",
    )
    .bind(user)
    .bind(&key)
    .bind(st.clock.now_ms() - 86_400_000)
    .fetch_optional(&st.db)
    .await
    .ok()
    .flatten();
    if let Some((p, status, ct, body)) = prior {
        if p != path {
            return ApiError::conflict("conflict_retry", "clé d'idempotence réutilisée sur une autre route").into_response();
        }
        let mut r = Response::new(Body::from(body));
        *r.status_mut() = StatusCode::from_u16(status as u16).unwrap_or(StatusCode::OK);
        if let Some(ct) = ct.and_then(|c| HeaderValue::from_str(&c).ok()) {
            r.headers_mut().insert("content-type", ct);
        }
        r.headers_mut().insert("idempotent-replayed", HeaderValue::from_static("true"));
        return r;
    }
    let resp = next.run(req).await;
    let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).map(String::from);
    if resp.status().is_server_error() || ct.as_deref().is_some_and(|c| c.starts_with("text/event-stream")) {
        return resp;
    }
    let (parts, body) = resp.into_parts();
    let Ok(bytes) = to_bytes(body, 4 << 20).await else {
        return ApiError::internal("réponse trop grosse pour l'idempotence").into_response();
    };
    let _ = sqlx::query(
        "insert into idempotency_keys (user_id, key, method, path, status, content_type, body, created_at_ms) values ($1,$2,'POST',$3,$4,$5,$6,$7)
         on conflict (user_id, key) do update set path = excluded.path, status = excluded.status, content_type = excluded.content_type, body = excluded.body, created_at_ms = excluded.created_at_ms",
    )
    .bind(user)
    .bind(&key)
    .bind(&path)
    .bind(parts.status.as_u16() as i32)
    .bind(&ct)
    .bind(bytes.as_ref())
    .bind(st.clock.now_ms())
    .execute(&st.db)
    .await;
    Response::from_parts(parts, Body::from(bytes))
}

/// Identifiant d'utilisateur d'un jeton (sans base).
pub fn bearer_user(st: &AppState, headers: &axum::http::HeaderMap) -> Option<Uuid> {
    let t = headers.get("authorization")?.to_str().ok()?.strip_prefix("Bearer ")?;
    crate::auth::parse_access_token(&st.cfg.signing_secret, t).map(|c| c.user_id)
}

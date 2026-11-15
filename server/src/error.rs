//! Erreur commune des routes REST (`api-serveur.md` §1.4 et §21).

use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::{json, Value};

/// Erreur d'API : code stable, statut HTTP, réessai.
#[derive(Debug, Clone)]
pub struct ApiError {
    /// Statut HTTP.
    pub status: StatusCode,
    /// Code stable du catalogue §21.
    pub code: &'static str,
    /// Message pour les journaux.
    pub message: String,
    /// Réessayable.
    pub retryable: bool,
    /// Délai conseillé.
    pub retry_after_ms: Option<u64>,
    /// Détails.
    pub details: Value,
}

/// Résultat des routes.
pub type ApiResult<T> = Result<T, ApiError>;

impl ApiError {
    /// Erreur générique.
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        let retryable = matches!(code, "rate_limited" | "server_busy" | "unavailable" | "resync_required");
        ApiError { status, code, message: message.into(), retryable, retry_after_ms: None, details: json!({}) }
    }
    /// Ajoute des détails.
    pub fn with_details(mut self, details: Value) -> Self {
        self.details = details;
        self
    }
    /// Délai de réessai.
    pub fn retry_after(mut self, ms: u64) -> Self {
        self.retry_after_ms = Some(ms);
        self.retryable = true;
        self
    }
    /// 400.
    pub fn invalid(msg: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "invalid_request", msg)
    }
    /// 401.
    pub fn unauthenticated() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "unauthenticated", "jeton absent ou expiré")
    }
    /// 401 identifiants.
    pub fn invalid_credentials() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "invalid_credentials", "identifiants invalides")
    }
    /// 403.
    pub fn forbidden() -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden", "rôle insuffisant")
    }
    /// 403 capacité.
    pub fn capability(cap: &str) -> Self {
        Self::new(StatusCode::FORBIDDEN, "capability_required", format!("capacité {cap} requise"))
            .with_details(json!({ "capability": cap }))
    }
    /// 403 quota.
    pub fn quota(counter: &str, resets_at_ms: Option<i64>) -> Self {
        let mut e = Self::new(StatusCode::FORBIDDEN, "quota_exceeded", format!("compteur {counter} épuisé"))
            .with_details(json!({ "counter": counter, "resets_at_ms": resets_at_ms }));
        e.retryable = resets_at_ms.is_some();
        e
    }
    /// 404.
    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", "introuvable")
    }
    /// 409.
    pub fn conflict(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, code, msg)
    }
    /// 413.
    pub fn too_large(code: &'static str) -> Self {
        Self::new(StatusCode::PAYLOAD_TOO_LARGE, code, "contenu trop gros")
    }
    /// 422.
    pub fn unprocessable(code: &'static str, msg: impl Into<String>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, msg)
    }
    /// 503.
    pub fn unavailable(msg: impl Into<String>) -> Self {
        Self::new(StatusCode::SERVICE_UNAVAILABLE, "unavailable", msg).retry_after(1000)
    }
    /// 500 (journalisé, réponse générique).
    pub fn internal(e: impl std::fmt::Display) -> Self {
        tracing::error!(error = %e, "erreur interne");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "server_busy", "erreur interne").retry_after(1000)
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}): {}", self.code, self.status, self.message)
    }
}

impl std::error::Error for ApiError {}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": {
            "code": self.code, "message": self.message, "retryable": self.retryable,
            "retry_after_ms": self.retry_after_ms, "details": self.details } });
        let mut r = (self.status, axum::Json(body)).into_response();
        if let Some(ms) = self.retry_after_ms {
            if let Ok(v) = HeaderValue::from_str(&ms.div_ceil(1000).to_string()) {
                r.headers_mut().insert("retry-after", v);
            }
        }
        r
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        match &e {
            sqlx::Error::RowNotFound => ApiError::not_found(),
            sqlx::Error::PoolTimedOut => ApiError::unavailable("base saturée"),
            _ => ApiError::internal(e),
        }
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        match e.downcast::<ApiError>() {
            Ok(a) => a,
            Err(e) => ApiError::internal(e),
        }
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(e: serde_json::Error) -> Self {
        ApiError::invalid(e.to_string())
    }
}

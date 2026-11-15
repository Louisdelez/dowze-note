//! Synchronisation des notes (§5) : acteur par note ([`hub`]), connexion WebSocket par appareil
//! ([`ws`]), règles de validation des ops ([`validate`]) et compaction ([`compact`]).

pub mod compact;
pub mod hub;
pub mod validate;
pub mod ws;

use nb_proto::ErrorCode;

/// Code texte stable d'un [`ErrorCode`] (catalogue §21).
pub fn code_str(c: ErrorCode) -> &'static str {
    use ErrorCode as C;
    match c {
        C::InvalidRequest => "invalid_request",
        C::Unauthenticated => "unauthenticated",
        C::InvalidCredentials => "invalid_credentials",
        C::Forbidden => "forbidden",
        C::CapabilityRequired => "capability_required",
        C::QuotaExceeded => "quota_exceeded",
        C::NoteLimitReached => "note_limit_reached",
        C::NotFound => "not_found",
        C::NoteExists => "note_exists",
        C::Stale => "stale",
        C::ResyncRequired => "resync_required",
        C::OpTooLarge => "op_too_large",
        C::InvalidOp => "invalid_op",
        C::SchemaUnsupported => "schema_unsupported",
        C::ClientOutdated => "client_outdated",
        C::RateLimited => "rate_limited",
        C::ServerBusy => "server_busy",
        C::Unavailable => "unavailable",
        C::OutOfOrder => "out_of_order",
        C::AssetPending => "asset_pending",
        C::NoteReadonly => "note_readonly",
        C::NotePurged => "note_purged",
        C::SessionFull => "session_full",
        C::CatchUpViaRest => "catch_up_via_rest",
        C::ConflictRetry => "conflict_retry",
    }
}

/// Erreur de fil.
pub fn wire_err(code: ErrorCode) -> nb_proto::WireError {
    nb_proto::WireError { code, retryable: code.default_retryable(), retry_after_ms: None }
}

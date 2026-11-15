//! Google Calendar API v3 : synchronisation incrémentale de l'agenda principal et canaux de
//! notification (`events.watch`).
//!
//! * Complète : `events.list?timeMin=<maintenant − 30 j>&singleEvents=false&showDeleted=false`,
//!   pages `nextPageToken`, puis `nextSyncToken` mémorisé ; les éléments non reçus sont
//!   supprimés.
//! * Incrémentale : `events.list?syncToken=…` (suppressions comprises, `status: cancelled`) ;
//!   `410 Gone` → jeton oublié, synchronisation complète.
//! * Les séries sont stockées avec leur `recurrence` et développées par `nb-calendar`.

use std::collections::BTreeSet;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use nb_calendar::providers::{google_item, ProviderItem};
use serde_json::json;

use super::{apply_items, oauth, provider_json, sweep_missing, Conn, SyncError};
use crate::util::{new_id, random_token};
use crate::AppState;

/// Synchronise une connexion Google ; renvoie le nombre de changements.
pub async fn sync(st: &AppState, conn: &Conn) -> Result<u64, SyncError> {
    match sync_once(st, conn, conn.sync_token.clone()).await {
        Err(SyncError::Gone) => {
            sqlx::query("update calendar_connections set sync_token = null where connection_id = $1").bind(conn.connection_id).execute(&st.db).await?;
            sync_once(st, conn, None).await
        }
        r => r,
    }
}

async fn sync_once(st: &AppState, conn: &Conn, sync_token: Option<String>) -> Result<u64, SyncError> {
    let s = &st.calsync.settings;
    let mut token = oauth::access_token(st, conn, false).await?;
    let full = sync_token.is_none();
    let time_min = nb_calendar::time::utc(st.clock.now_ms() - s.window_past_days * 86_400_000).format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let url = format!("{}/calendars/primary/events", s.google_api_base);
    let mut page: Option<String> = None;
    let mut changed = 0u64;
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut next_sync: Option<String> = None;
    for _ in 0..200 {
        let mut q: Vec<(&str, String)> = vec![("maxResults", "250".into()), ("singleEvents", "false".into())];
        match &sync_token {
            Some(t) => q.push(("syncToken", t.clone())),
            None => {
                q.push(("timeMin", time_min.clone()));
                q.push(("showDeleted", "false".into()));
            }
        }
        if let Some(p) = &page {
            q.push(("pageToken", p.clone()));
        }
        let (status, v) = provider_json(st, conn, &mut token, &|t| st.http.get(&url).bearer_auth(t).query(&q)).await?;
        match status {
            200 => {}
            410 => return Err(SyncError::Gone),
            403 => return Err(SyncError::NoAccess),
            _ => return Err(SyncError::Other(format!("Google events.list : {status} {}", v["error"]["message"].as_str().unwrap_or("")))),
        }
        let items: Vec<ProviderItem> = v["items"].as_array().map(|a| a.iter().filter_map(google_item).collect()).unwrap_or_default();
        if full {
            seen.extend(items.iter().filter(|i| !matches!(i, ProviderItem::Removed { .. })).map(|i| i.item_id().to_string()));
        }
        changed += apply_items(st, conn.user_id, conn.connection_id, "google", items).await?;
        page = v["nextPageToken"].as_str().map(str::to_string);
        if page.is_none() {
            next_sync = v["nextSyncToken"].as_str().map(str::to_string);
            break;
        }
    }
    if full {
        changed += sweep_missing(st, conn.user_id, conn.connection_id, &seen).await?;
    }
    sqlx::query("update calendar_connections set sync_token = coalesce($2, sync_token) where connection_id = $1").bind(conn.connection_id).bind(next_sync).execute(&st.db).await?;
    Ok(changed)
}

/// Ouvre un canal `events.watch` (7 jours), ou le renouvelle s'il expire dans moins d'un jour :
/// le nouveau canal est ouvert avant l'arrêt de l'ancien.
pub async fn ensure_watch(st: &AppState, conn: &Conn) -> Result<(), SyncError> {
    let s = &st.calsync.settings;
    let Some(base) = &s.webhook_base else { return Ok(()) };
    let now = st.clock.now_ms();
    if conn.push_channel_id.is_some() && conn.push_expires_at_ms.is_some_and(|e| e > now + 86_400_000) {
        return Ok(());
    }
    let mut token = oauth::access_token(st, conn, false).await?;
    let channel = new_id().to_string();
    let secret = random_token();
    let body = json!({ "id": channel, "type": "web_hook", "address": format!("{base}/v1/calendar/webhooks/google"), "token": secret, "params": { "ttl": "604800" } });
    let url = format!("{}/calendars/primary/events/watch", s.google_api_base);
    let (status, v) = provider_json(st, conn, &mut token, &|t| st.http.post(&url).bearer_auth(t).json(&body)).await?;
    if !(200..300).contains(&status) {
        return Err(SyncError::Other(format!("Google events.watch : {status}")));
    }
    let expires = v["expiration"].as_str().and_then(|e| e.parse::<i64>().ok()).or_else(|| v["expiration"].as_i64()).unwrap_or(now + 7 * 86_400_000);
    let old = (conn.push_channel_id.clone(), conn.push_resource_id.clone());
    sqlx::query("update calendar_connections set push_channel_id = $2, push_resource_id = $3, push_token = $4, push_expires_at_ms = $5 where connection_id = $1")
        .bind(conn.connection_id)
        .bind(&channel)
        .bind(v["resourceId"].as_str())
        .bind(&secret)
        .bind(expires)
        .execute(&st.db)
        .await?;
    if let (Some(id), Some(res)) = old {
        stop(st, conn, &mut token, &id, &res).await;
    }
    Ok(())
}

async fn stop(st: &AppState, conn: &Conn, token: &mut String, id: &str, resource: &str) {
    let url = format!("{}/channels/stop", st.calsync.settings.google_api_base);
    let body = json!({ "id": id, "resourceId": resource });
    if let Err(e) = provider_json(st, conn, token, &|t| st.http.post(&url).bearer_auth(t).json(&body)).await {
        tracing::warn!(error = %e, "Google channels.stop en échec");
    }
}

/// Arrête le canal (déconnexion).
pub async fn stop_watch(st: &AppState, conn: &Conn) {
    if let (Some(id), Some(res)) = (&conn.push_channel_id, &conn.push_resource_id) {
        if let Ok(mut token) = oauth::access_token(st, conn, false).await {
            stop(st, conn, &mut token, id, res).await;
        }
    }
}

/// `POST /v1/calendar/webhooks/google` : en-têtes `X-Goog-Channel-ID`, `X-Goog-Channel-Token`,
/// `X-Goog-Resource-State` (`sync` à l'ouverture, puis `exists` / `not_exists`). Le jeton du canal
/// est vérifié ; la synchronisation est lancée en tâche de fond. Toujours 200 pour un canal connu
/// (sinon Google réessaie), 404 pour un canal inconnu (Google arrête alors d'envoyer).
pub async fn webhook(State(st): State<AppState>, headers: HeaderMap) -> StatusCode {
    let h = |k: &str| headers.get(k).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let channel = h("x-goog-channel-id");
    let token = h("x-goog-channel-token");
    let state = h("x-goog-resource-state");
    if channel.is_empty() {
        return StatusCode::BAD_REQUEST;
    }
    let row: Option<(uuid::Uuid, Option<String>)> =
        match sqlx::query_as("select connection_id, push_token from calendar_connections where push_channel_id = $1 and provider = 'google' and managed").bind(&channel).fetch_optional(&st.db).await {
            Ok(r) => r,
            Err(_) => return StatusCode::SERVICE_UNAVAILABLE,
        };
    let Some((id, expected)) = row else { return StatusCode::NOT_FOUND };
    if !expected.is_some_and(|e| constant_eq(e.as_bytes(), token.as_bytes())) {
        return StatusCode::FORBIDDEN;
    }
    if state != "sync" {
        let _ = sqlx::query("update calendar_connections set dirty = true where connection_id = $1").bind(id).execute(&st.db).await;
        super::spawn_sync(&st, id);
    }
    StatusCode::OK
}

/// Comparaison à temps constant.
pub(crate) fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

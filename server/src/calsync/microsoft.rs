//! Microsoft Graph : `calendarView/delta` et abonnements aux changements.
//!
//! * Fenêtre `[maintenant − 30 j, maintenant + 365 j]` fixée à la synchronisation complète ;
//!   pages `@odata.nextLink`, puis `@odata.deltaLink` mémorisé. Quand il reste moins de 60 jours
//!   de fenêtre, une nouvelle synchronisation complète la fait glisser.
//! * `410` / `SyncStateNotFound` → synchronisation complète.
//! * Les occurrences arrivent déjà développées (`seriesMasterId` → clé de série) ; heures en UTC
//!   (`Prefer: outlook.timezone="UTC"`).
//! * Abonnement `me/events` (`created,updated,deleted`), `clientState` secret, expiration
//!   ≈ 70 h renouvelée par la boucle de fond.

use std::collections::BTreeSet;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use nb_calendar::providers::{graph_item, ProviderItem};
use serde::Deserialize;
use serde_json::{json, Value};

use super::google::constant_eq;
use super::{apply_items, oauth, provider_json, sweep_missing, Conn, SyncError};
use crate::util::random_token;
use crate::AppState;

const PREFER: &str = "odata.maxpagesize=200, outlook.timezone=\"UTC\"";
/// Durée d'un abonnement (Graph accepte jusqu'à 4 230 min pour les événements).
const SUBSCRIPTION_MINUTES: i64 = 4200;

fn iso(ms: i64) -> String {
    nb_calendar::time::utc(ms).format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// Synchronise une connexion Microsoft ; renvoie le nombre de changements.
pub async fn sync(st: &AppState, conn: &Conn) -> Result<u64, SyncError> {
    let now = st.clock.now_ms();
    let window_ok = conn.sync_window_end_ms.is_some_and(|e| e - now > 60 * 86_400_000);
    let link = conn.sync_token.clone().filter(|_| window_ok);
    match sync_once(st, conn, link).await {
        Err(SyncError::Gone) => sync_once(st, conn, None).await,
        r => r,
    }
}

async fn sync_once(st: &AppState, conn: &Conn, delta_link: Option<String>) -> Result<u64, SyncError> {
    let s = &st.calsync.settings;
    let base = s.graph_api_base.trim_end_matches('/').to_string();
    let now = st.clock.now_ms();
    let full = delta_link.is_none();
    let (w_start, w_end) = if full { (now - s.window_past_days * 86_400_000, now + s.window_future_days * 86_400_000) } else { (conn.sync_window_start_ms.unwrap_or(0), conn.sync_window_end_ms.unwrap_or(0)) };
    let mut url = match delta_link {
        Some(l) => l,
        None => {
            let mut u = url::Url::parse(&format!("{base}/me/calendarView/delta")).map_err(|e| SyncError::Other(e.to_string()))?;
            u.query_pairs_mut().append_pair("startDateTime", &iso(w_start)).append_pair("endDateTime", &iso(w_end));
            u.to_string()
        }
    };
    let mut token = oauth::access_token(st, conn, false).await?;
    let mut changed = 0u64;
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut delta: Option<String> = None;
    for _ in 0..500 {
        // Les liens suivants viennent de Graph : on n'en suit aucun hors de la base configurée.
        if !url.starts_with(&base) {
            return Err(SyncError::Other("lien Graph hors de la base".into()));
        }
        let u = url.clone();
        let (status, v) = provider_json(st, conn, &mut token, &|t| st.http.get(&u).bearer_auth(t).header("Prefer", PREFER)).await?;
        match status {
            200 => {}
            410 => return Err(SyncError::Gone),
            400 | 404 if v["error"]["code"].as_str().is_some_and(|c| c.contains("SyncState") || c == "ResyncRequired") => return Err(SyncError::Gone),
            403 => return Err(SyncError::NoAccess),
            _ => return Err(SyncError::Other(format!("Graph calendarView/delta : {status} {}", v["error"]["code"].as_str().unwrap_or("")))),
        }
        let items: Vec<ProviderItem> = v["value"].as_array().map(|a| a.iter().filter_map(graph_item).collect()).unwrap_or_default();
        if full {
            seen.extend(items.iter().filter(|i| !matches!(i, ProviderItem::Removed { .. })).map(|i| i.item_id().to_string()));
        }
        changed += apply_items(st, conn.user_id, conn.connection_id, "microsoft", items).await?;
        if let Some(n) = v["@odata.nextLink"].as_str() {
            url = n.to_string();
            continue;
        }
        delta = v["@odata.deltaLink"].as_str().map(str::to_string);
        break;
    }
    if full {
        changed += sweep_missing(st, conn.user_id, conn.connection_id, &seen).await?;
    }
    sqlx::query("update calendar_connections set sync_token = $2, sync_window_start_ms = $3, sync_window_end_ms = $4 where connection_id = $1")
        .bind(conn.connection_id)
        .bind(delta)
        .bind(w_start)
        .bind(w_end)
        .execute(&st.db)
        .await?;
    Ok(changed)
}

/// Crée l'abonnement aux changements, ou le prolonge s'il expire dans moins d'un jour.
pub async fn ensure_subscription(st: &AppState, conn: &Conn) -> Result<(), SyncError> {
    let s = &st.calsync.settings;
    let Some(hook_base) = &s.webhook_base else { return Ok(()) };
    let now = st.clock.now_ms();
    if conn.push_channel_id.is_some() && conn.push_expires_at_ms.is_some_and(|e| e > now + 86_400_000) {
        return Ok(());
    }
    let base = s.graph_api_base.trim_end_matches('/');
    let expires = now + SUBSCRIPTION_MINUTES * 60_000;
    let mut token = oauth::access_token(st, conn, false).await?;
    if let Some(id) = &conn.push_channel_id {
        let url = format!("{base}/subscriptions/{id}");
        let body = json!({ "expirationDateTime": iso(expires) });
        let (status, _) = provider_json(st, conn, &mut token, &|t| st.http.patch(&url).bearer_auth(t).json(&body)).await?;
        if (200..300).contains(&status) {
            sqlx::query("update calendar_connections set push_expires_at_ms = $2 where connection_id = $1").bind(conn.connection_id).bind(expires).execute(&st.db).await?;
            return Ok(());
        }
        // Abonnement disparu (404) : on en crée un nouveau.
    }
    let client_state = random_token();
    let body = json!({
        "changeType": "created,updated,deleted",
        "notificationUrl": format!("{hook_base}/v1/calendar/webhooks/microsoft"),
        "resource": "me/events",
        "expirationDateTime": iso(expires),
        "clientState": client_state,
    });
    let url = format!("{base}/subscriptions");
    let (status, v) = provider_json(st, conn, &mut token, &|t| st.http.post(&url).bearer_auth(t).json(&body)).await?;
    if !(200..300).contains(&status) {
        return Err(SyncError::Other(format!("Graph subscriptions : {status} {}", v["error"]["code"].as_str().unwrap_or(""))));
    }
    sqlx::query("update calendar_connections set push_channel_id = $2, push_token = $3, push_expires_at_ms = $4, push_resource_id = null where connection_id = $1")
        .bind(conn.connection_id)
        .bind(v["id"].as_str())
        .bind(&client_state)
        .bind(expires)
        .execute(&st.db)
        .await?;
    Ok(())
}

/// Supprime l'abonnement (déconnexion).
pub async fn delete_subscription(st: &AppState, conn: &Conn) {
    let Some(id) = &conn.push_channel_id else { return };
    let Ok(mut token) = oauth::access_token(st, conn, false).await else { return };
    let url = format!("{}/subscriptions/{id}", st.calsync.settings.graph_api_base.trim_end_matches('/'));
    if let Err(e) = provider_json(st, conn, &mut token, &|t| st.http.delete(&url).bearer_auth(t)).await {
        tracing::warn!(error = %e, "Graph : suppression de l'abonnement en échec");
    }
}

/// Requête du webhook Graph.
#[derive(Deserialize)]
pub struct HookQuery {
    /// Jeton de validation de l'abonnement.
    #[serde(rename = "validationToken")]
    pub validation_token: Option<String>,
}

/// `POST /v1/calendar/webhooks/microsoft` : validation (`?validationToken=` → écho en
/// `text/plain`), puis notifications `{value: [{subscriptionId, clientState, …}]}` ; le
/// `clientState` est vérifié et la synchronisation lancée en tâche de fond. Réponse 202.
pub async fn webhook(State(st): State<AppState>, Query(q): Query<HookQuery>, body: Bytes) -> Response {
    if let Some(t) = q.validation_token {
        return (StatusCode::OK, [(header::CONTENT_TYPE, "text/plain")], t).into_response();
    }
    let v: Value = serde_json::from_slice(&body).unwrap_or_default();
    for n in v["value"].as_array().cloned().unwrap_or_default() {
        let (Some(sub), Some(cs)) = (n["subscriptionId"].as_str(), n["clientState"].as_str()) else { continue };
        let row: Option<(uuid::Uuid, Option<String>)> = sqlx::query_as("select connection_id, push_token from calendar_connections where push_channel_id = $1 and provider = 'microsoft' and managed")
            .bind(sub)
            .fetch_optional(&st.db)
            .await
            .ok()
            .flatten();
        let Some((id, expected)) = row else { continue };
        if !expected.is_some_and(|e| constant_eq(e.as_bytes(), cs.as_bytes())) {
            tracing::warn!("Graph : clientState invalide");
            continue;
        }
        let _ = sqlx::query("update calendar_connections set dirty = true where connection_id = $1").bind(id).execute(&st.db).await;
        super::spawn_sync(&st, id);
    }
    StatusCode::ACCEPTED.into_response()
}

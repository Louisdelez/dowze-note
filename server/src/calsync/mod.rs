//! Calendrier, phase 5 : synchronisation serveur des agendas (api-serveur §16).
//!
//! * [`oauth`] : connexion OAuth 2.0 + PKCE propre au calendrier (Google, Microsoft), sans
//!   dépendre de la connexion OIDC du compte ; jeton de rafraîchissement **et** jeton d'accès
//!   chiffrés (AES-GCM, `DOWZE_NOTE_DATA_KEY`), rafraîchissement avec rotation, `invalid_grant` →
//!   santé `revoked`, portée d'agenda refusée → `no_access`. Secrets clients lus **uniquement**
//!   dans l'environnement (`DOWZE_NOTE_CALENDAR_{GOOGLE,MICROSOFT}_CLIENT_ID` / `_CLIENT_SECRET`, à
//!   défaut ceux de l'OIDC du même fournisseur).
//! * [`google`] : `events.list` incrémental (`syncToken`, `410 Gone` → resynchronisation
//!   complète), séries développées ici avec `nb-calendar` ; canaux `events.watch` +
//!   `channels.stop`, webhook `POST /v1/calendar/webhooks/google`.
//! * [`microsoft`] : `calendarView/delta` (`@odata.nextLink` / `@odata.deltaLink`, fenêtre
//!   glissante), abonnements `POST /subscriptions` (validation `validationToken`, `clientState`),
//!   webhook `POST /v1/calendar/webhooks/microsoft`.
//! * [`ics`] : flux ICS interrogés par le serveur (URL chiffrée), `ETag` / `Last-Modified`,
//!   protections SSRF (https, adresses publiques seulement, adresse résolue épinglée, 5
//!   redirections, 20 s, 5 Mo).
//! * [`syllabus`] : `POST /v1/calendar/syllabus/extract` par le trait [`crate::ai::AiProvider`].
//!
//! Les éléments reçus sont stockés bruts (`calendar_items`, format
//! `nb_calendar::providers::ProviderItem`) avec une séquence par utilisateur : `GET
//! /v1/calendar/events` les développe sur l'intervalle demandé, `GET /v1/calendar/changes`
//! donne aux clients les séries modifiées depuis leur séquence, et chaque changement est annoncé
//! par WebSocket (`notify {"type": "calendar_changed", "seq"}`).

pub mod google;
pub mod ics;
pub mod microsoft;
pub mod oauth;
pub mod syllabus;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use dashmap::DashMap;
use nb_calendar::providers::{assemble, ProviderItem};
use nb_calendar::{Occurrence, Persona};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::bus::{BusEvent, UserEvent};
use crate::error::{ApiError, ApiResult};
use crate::AppState;

/// Client OAuth d'un fournisseur de calendrier.
#[derive(Clone, Debug)]
pub struct OAuthClient {
    /// Identifiant client.
    pub client_id: String,
    /// Secret (environnement uniquement).
    pub client_secret: Option<String>,
    /// Point d'autorisation.
    pub auth_url: String,
    /// Point de jeton.
    pub token_url: String,
    /// Révocation (Google).
    pub revoke_url: Option<String>,
    /// Portées.
    pub scopes: String,
}

/// Réglages de la synchronisation.
#[derive(Clone, Debug)]
pub struct Settings {
    /// Google (absent : connexion par l'ancien parcours OIDC, ou indisponible).
    pub google: Option<OAuthClient>,
    /// Microsoft.
    pub microsoft: Option<OAuthClient>,
    /// Base de l'API Google Calendar v3.
    pub google_api_base: String,
    /// Base de Microsoft Graph.
    pub graph_api_base: String,
    /// Base publique **https** des webhooks ; absente : pas de notifications en direct (scrutation).
    pub webhook_base: Option<String>,
    /// Ancienneté maximale d'une synchronisation avant `GET /v1/calendar/events` (5 min).
    pub sync_interval_ms: i64,
    /// Intervalle de scrutation des flux ICS.
    pub ics_poll_interval_ms: i64,
    /// Accepte `http` pour les flux ICS (tests uniquement).
    pub ics_allow_http: bool,
    /// Accepte les adresses privées et de bouclage pour les flux ICS (tests uniquement).
    pub ics_allow_private: bool,
    /// Fenêtre de synchronisation : jours passés.
    pub window_past_days: i64,
    /// Fenêtre de synchronisation (Graph) : jours futurs.
    pub window_future_days: i64,
    /// Période de la boucle de fond (0 : désactivée).
    pub background_tick_ms: u64,
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.trim().is_empty())
}

impl Settings {
    /// Réglages d'après l'environnement. Aucun secret n'a de valeur par défaut.
    pub fn from_env(public_url: &str) -> Settings {
        let client = |p: &str| -> Option<(String, Option<String>)> {
            let id = env(&format!("DOWZE_NOTE_CALENDAR_{p}_CLIENT_ID")).or_else(|| env(&format!("DOWZE_NOTE_OIDC_{p}_CLIENT_ID")))?;
            let secret = env(&format!("DOWZE_NOTE_CALENDAR_{p}_CLIENT_SECRET")).or_else(|| env(&format!("DOWZE_NOTE_OIDC_{p}_CLIENT_SECRET")));
            Some((id, secret))
        };
        let google = client("GOOGLE").map(|(client_id, client_secret)| OAuthClient {
            client_id,
            client_secret,
            auth_url: env("DOWZE_NOTE_CALENDAR_GOOGLE_AUTH_URL").unwrap_or_else(|| "https://accounts.google.com/o/oauth2/v2/auth".into()),
            token_url: env("DOWZE_NOTE_CALENDAR_GOOGLE_TOKEN_URL").unwrap_or_else(|| "https://oauth2.googleapis.com/token".into()),
            revoke_url: Some(env("DOWZE_NOTE_CALENDAR_GOOGLE_REVOKE_URL").unwrap_or_else(|| "https://oauth2.googleapis.com/revoke".into())),
            scopes: "openid email https://www.googleapis.com/auth/calendar.readonly".into(),
        });
        let tenant = env("DOWZE_NOTE_CALENDAR_MICROSOFT_TENANT").unwrap_or_else(|| "common".into());
        let microsoft = client("MICROSOFT").map(|(client_id, client_secret)| OAuthClient {
            client_id,
            client_secret,
            auth_url: format!("https://login.microsoftonline.com/{tenant}/oauth2/v2.0/authorize"),
            token_url: format!("https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token"),
            revoke_url: None,
            scopes: "openid email offline_access User.Read Calendars.Read".into(),
        });
        let webhook_base = env("DOWZE_NOTE_CALENDAR_WEBHOOK_BASE").or_else(|| Some(public_url.to_string())).filter(|u| u.starts_with("https://")).map(|u| u.trim_end_matches('/').to_string());
        let num = |k: &str, d: i64| env(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        Settings {
            google,
            microsoft,
            google_api_base: env("DOWZE_NOTE_CALENDAR_GOOGLE_API_BASE").unwrap_or_else(|| "https://www.googleapis.com/calendar/v3".into()),
            graph_api_base: env("DOWZE_NOTE_CALENDAR_GRAPH_API_BASE").unwrap_or_else(|| "https://graph.microsoft.com/v1.0".into()),
            webhook_base,
            sync_interval_ms: num("DOWZE_NOTE_CALENDAR_SYNC_INTERVAL_SECS", 300) * 1000,
            ics_poll_interval_ms: num("DOWZE_NOTE_ICS_POLL_INTERVAL_SECS", 1800) * 1000,
            ics_allow_http: false,
            ics_allow_private: false,
            window_past_days: 30,
            window_future_days: 365,
            background_tick_ms: 60_000,
        }
    }

    /// Client OAuth d'un fournisseur.
    pub fn oauth(&self, provider: &str) -> Option<&OAuthClient> {
        match provider {
            "google" => self.google.as_ref(),
            "microsoft" => self.microsoft.as_ref(),
            _ => None,
        }
    }
}

/// Moteur de synchronisation (dans l'état de l'application).
pub struct CalSync {
    /// Réglages.
    pub settings: Settings,
    locks: DashMap<Uuid, Arc<tokio::sync::Mutex<()>>>,
}

impl CalSync {
    /// Nouveau moteur.
    pub fn new(settings: Settings) -> Self {
        CalSync { settings, locks: DashMap::new() }
    }

    /// Verrou d'une source (une seule synchronisation à la fois par connexion ou flux).
    pub fn lock(&self, id: Uuid) -> Arc<tokio::sync::Mutex<()>> {
        self.locks.entry(id).or_default().clone()
    }
}

/// Connexion gérée (ligne de `calendar_connections`).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Conn {
    /// Identifiant.
    pub connection_id: Uuid,
    /// Utilisateur.
    pub user_id: Uuid,
    /// `google` ou `microsoft`.
    pub provider: String,
    /// Compte.
    pub account_email: String,
    /// Santé.
    pub health: String,
    /// Jeton de rafraîchissement chiffré.
    pub refresh_token_enc: Option<Vec<u8>>,
    /// Jeton d'accès chiffré.
    pub access_token_enc: Option<Vec<u8>>,
    /// Expiration du jeton d'accès.
    pub access_expires_at_ms: Option<i64>,
    /// Jeton de synchronisation.
    pub sync_token: Option<String>,
    /// Début de fenêtre (Graph).
    pub sync_window_start_ms: Option<i64>,
    /// Fin de fenêtre (Graph).
    pub sync_window_end_ms: Option<i64>,
    /// Dernière synchronisation réussie.
    pub last_sync_at_ms: Option<i64>,
    /// Canal (Google) ou abonnement (Graph).
    pub push_channel_id: Option<String>,
    /// `resourceId` Google.
    pub push_resource_id: Option<String>,
    /// Jeton du canal / `clientState`.
    pub push_token: Option<String>,
    /// Expiration du canal.
    pub push_expires_at_ms: Option<i64>,
    /// Notification reçue.
    pub dirty: bool,
}

const CONN_COLS: &str = "connection_id, user_id, provider, account_email, health, refresh_token_enc, access_token_enc, access_expires_at_ms, sync_token, \
    sync_window_start_ms, sync_window_end_ms, last_sync_at_ms, push_channel_id, push_resource_id, push_token, push_expires_at_ms, dirty";

/// Relit une connexion gérée.
pub async fn load_conn(st: &AppState, id: Uuid) -> ApiResult<Option<Conn>> {
    Ok(sqlx::query_as::<_, Conn>(&format!("select {CONN_COLS} from calendar_connections where connection_id = $1 and managed")).bind(id).fetch_optional(&st.db).await?)
}

/// Erreur de synchronisation.
#[derive(Debug)]
pub enum SyncError {
    /// Jeton révoqué (`invalid_grant`) : reconnecter.
    Revoked,
    /// Portée d'agenda absente ou refusée (403).
    NoAccess,
    /// Jeton de synchronisation expiré (410) : resynchronisation complète.
    Gone,
    /// Autre (réseau, 5xx…).
    Other(String),
}

impl std::fmt::Display for SyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncError::Revoked => f.write_str("jeton révoqué"),
            SyncError::NoAccess => f.write_str("accès à l'agenda refusé"),
            SyncError::Gone => f.write_str("jeton de synchronisation expiré"),
            SyncError::Other(e) => f.write_str(e),
        }
    }
}

impl From<sqlx::Error> for SyncError {
    fn from(e: sqlx::Error) -> Self {
        SyncError::Other(e.to_string())
    }
}

impl From<ApiError> for SyncError {
    fn from(e: ApiError) -> Self {
        SyncError::Other(format!("{e:?}"))
    }
}

impl From<reqwest::Error> for SyncError {
    fn from(e: reqwest::Error) -> Self {
        SyncError::Other(e.to_string())
    }
}

// ------------------------------------------------------------------------------- stockage

/// Racine d'un élément : la série d'une exception, sinon l'élément lui-même.
fn root_of(item: &ProviderItem) -> String {
    match item {
        ProviderItem::Exception { series_uid, .. } => series_uid.clone(),
        other => other.item_id().to_string(),
    }
}

async fn next_seq(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, user: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("insert into calendar_seq (user_id, seq) values ($1, 1) on conflict (user_id) do update set seq = calendar_seq.seq + 1 returning seq").bind(user).fetch_one(&mut **tx).await
}

/// Écrit un lot d'éléments d'une source (une séquence pour tout le lot). `Removed` marque
/// l'élément (et les exceptions d'une série) supprimés. Renvoie le nombre de lignes changées.
pub async fn apply_items(st: &AppState, user: Uuid, source: Uuid, provider: &str, items: Vec<ProviderItem>) -> Result<u64, SyncError> {
    if items.is_empty() {
        return Ok(0);
    }
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    let seq = next_seq(&mut tx, user).await?;
    let mut changed = 0u64;
    for it in items {
        match &it {
            ProviderItem::Removed { item_id } => {
                let r = sqlx::query("update calendar_items set deleted = true, seq = $4, updated_at_ms = $5 where user_id = $1 and source_id = $2 and (item_id = $3 or root_id = $3) and not deleted")
                    .bind(user)
                    .bind(source)
                    .bind(item_id)
                    .bind(seq)
                    .bind(now)
                    .execute(&mut *tx)
                    .await?;
                changed += r.rows_affected();
            }
            _ => {
                let data = serde_json::to_value(&it).map_err(|e| SyncError::Other(e.to_string()))?;
                let r = sqlx::query(
                    "insert into calendar_items (user_id, source_id, provider, item_id, root_id, data, deleted, seq, updated_at_ms) values ($1,$2,$3,$4,$5,$6,false,$7,$8)
                     on conflict (user_id, source_id, item_id) do update set data = excluded.data, root_id = excluded.root_id, deleted = false, seq = excluded.seq, updated_at_ms = excluded.updated_at_ms
                     where calendar_items.deleted or calendar_items.data is distinct from excluded.data",
                )
                .bind(user)
                .bind(source)
                .bind(provider)
                .bind(it.item_id())
                .bind(root_of(&it))
                .bind(data)
                .bind(seq)
                .bind(now)
                .execute(&mut *tx)
                .await?;
                changed += r.rows_affected();
            }
        }
    }
    if changed == 0 {
        tx.rollback().await?;
        return Ok(0);
    }
    tx.commit().await?;
    Ok(changed)
}

/// Fin d'une synchronisation complète : les éléments non reçus sont supprimés.
pub async fn sweep_missing(st: &AppState, user: Uuid, source: Uuid, keep: &BTreeSet<String>) -> Result<u64, SyncError> {
    let ids: Vec<String> = keep.iter().cloned().collect();
    let mut tx = st.db.begin().await?;
    let seq = next_seq(&mut tx, user).await?;
    let r = sqlx::query("update calendar_items set deleted = true, seq = $3, updated_at_ms = $4 where user_id = $1 and source_id = $2 and not deleted and not (item_id = any($5))")
        .bind(user)
        .bind(source)
        .bind(seq)
        .bind(st.clock.now_ms())
        .bind(&ids)
        .execute(&mut *tx)
        .await?;
    if r.rows_affected() == 0 {
        tx.rollback().await?;
    } else {
        tx.commit().await?;
    }
    Ok(r.rows_affected())
}

/// Supprime tous les éléments d'une source (déconnexion) en laissant des pierres tombales.
pub async fn drop_source(st: &AppState, user: Uuid, source: Uuid) -> Result<u64, SyncError> {
    sweep_missing(st, user, source, &BTreeSet::new()).await
}

/// Annonce un changement : cache des événements vidé, `notify calendar_changed` par WebSocket.
pub async fn announce(st: &AppState, user: Uuid) {
    st.calendar_cache.0.remove(&user);
    let seq: i64 = sqlx::query_scalar("select seq from calendar_seq where user_id = $1").bind(user).fetch_optional(&st.db).await.ok().flatten().unwrap_or(0);
    st.bus.publish(BusEvent::User { user_id: user, event: UserEvent::Notify { json: json!({ "type": "calendar_changed", "seq": seq }).to_string() } }).await;
}

/// Santé et erreur d'une connexion après une synchronisation.
pub async fn record_result(st: &AppState, conn: Uuid, r: &Result<u64, SyncError>) {
    let now = st.clock.now_ms();
    let q = match r {
        Ok(_) => sqlx::query("update calendar_connections set health = 'healthy', last_error = null, last_sync_at_ms = $2, dirty = false where connection_id = $1").bind(conn).bind(now),
        Err(e) => {
            let health = match e {
                SyncError::Revoked => "revoked",
                SyncError::NoAccess => "no_access",
                _ => "refresh_failing",
            };
            sqlx::query("update calendar_connections set health = $2, last_error = $3 where connection_id = $1").bind(conn).bind(health).bind(e.to_string())
        }
    };
    if let Err(e) = q.execute(&st.db).await {
        tracing::warn!(error = %e, "état de connexion non enregistré");
    }
}

/// Synchronise une connexion gérée (verrouillée) ; annonce les changements.
pub async fn sync_connection(st: &AppState, id: Uuid) -> Result<u64, SyncError> {
    let lock = st.calsync.lock(id);
    let _g = lock.lock().await;
    let Some(conn) = load_conn(st, id).await? else { return Ok(0) };
    let r = match conn.provider.as_str() {
        "google" => google::sync(st, &conn).await,
        "microsoft" => microsoft::sync(st, &conn).await,
        _ => Ok(0),
    };
    record_result(st, id, &r).await;
    if let Err(e) = &r {
        tracing::warn!(error = %e, provider = %conn.provider, "synchronisation du calendrier en échec");
    }
    if matches!(r, Ok(n) if n > 0) {
        announce(st, conn.user_id).await;
    }
    r
}

/// Lance une synchronisation en tâche de fond.
pub fn spawn_sync(st: &AppState, id: Uuid) {
    let st = st.clone();
    tokio::spawn(async move {
        let _ = sync_connection(&st, id).await;
    });
}

/// Après la connexion : synchronisation initiale et canal de notification.
pub fn spawn_after_connect(st: &AppState, id: Uuid) {
    let st = st.clone();
    tokio::spawn(async move {
        let _ = sync_connection(&st, id).await;
        let _ = ensure_push(&st, id).await;
    });
}

/// Crée ou renouvelle le canal de notification d'une connexion (si une base de webhooks https
/// est configurée).
pub async fn ensure_push(st: &AppState, id: Uuid) -> Result<(), SyncError> {
    if st.calsync.settings.webhook_base.is_none() {
        return Ok(());
    }
    let Some(conn) = load_conn(st, id).await? else { return Ok(()) };
    match conn.provider.as_str() {
        "google" => google::ensure_watch(st, &conn).await,
        "microsoft" => microsoft::ensure_subscription(st, &conn).await,
        _ => Ok(()),
    }
}

/// Déconnexion d'une connexion gérée : canal arrêté, jeton révoqué (Google), éléments supprimés.
/// Appelée par `DELETE /v1/calendar/connections/{id}` avant la suppression de la ligne.
pub async fn on_disconnect(st: &AppState, user: Uuid, id: Uuid) {
    let Ok(Some(conn)) = load_conn(st, id).await else { return };
    if conn.user_id != user {
        return;
    }
    match conn.provider.as_str() {
        "google" => google::stop_watch(st, &conn).await,
        "microsoft" => microsoft::delete_subscription(st, &conn).await,
        _ => {}
    }
    oauth::revoke(st, &conn).await;
    if matches!(drop_source(st, user, id).await, Ok(n) if n > 0) {
        announce(st, user).await;
    }
}

// ------------------------------------------------------------------------------- lecture

/// Fuseau et profil de l'utilisateur.
pub async fn user_prefs(st: &AppState, user: Uuid) -> ApiResult<(nb_calendar::Tz, Persona)> {
    let row: Option<(String, Option<String>)> = sqlx::query_as("select timezone, persona from users where user_id = $1").bind(user).fetch_optional(&st.db).await?;
    let (tz, persona) = row.unwrap_or(("UTC".into(), None));
    let tz = nb_calendar::time::resolve_tz(&tz).unwrap_or(nb_calendar::Tz::UTC);
    let persona = if persona.as_deref().is_some_and(|p| p.starts_with("pro") || p.contains("work")) { Persona::Professional } else { Persona::Student };
    Ok((tz, persona))
}

async fn load_items(st: &AppState, user: Uuid, roots: Option<&[(Uuid, String)]>) -> ApiResult<Vec<(Uuid, String, String, ProviderItem, bool)>> {
    let rows: Vec<(Uuid, String, String, Value, bool)> = match roots {
        None => sqlx::query_as("select source_id, provider, root_id, data, deleted from calendar_items where user_id = $1 and not deleted").bind(user).fetch_all(&st.db).await?,
        Some(r) => {
            let sources: Vec<Uuid> = r.iter().map(|x| x.0).collect();
            let ids: Vec<String> = r.iter().map(|x| x.1.clone()).collect();
            sqlx::query_as(
                "select i.source_id, i.provider, i.root_id, i.data, i.deleted from calendar_items i join unnest($2::uuid[], $3::text[]) as r(s, id) on i.source_id = r.s and i.root_id = r.id where i.user_id = $1",
            )
            .bind(user)
            .bind(&sources)
            .bind(&ids)
            .fetch_all(&st.db)
            .await?
        }
    };
    Ok(rows.into_iter().filter_map(|(s, p, root, d, del)| serde_json::from_value::<ProviderItem>(d).ok().map(|it| (s, p, root, it, del))).collect())
}

/// Occurrences des sources synchronisées (connexions gérées, flux ICS du serveur) sur
/// `[from, to)`.
pub async fn occurrences(st: &AppState, user: Uuid, from: i64, to: i64) -> ApiResult<Vec<Occurrence>> {
    let (tz, persona) = user_prefs(st, user).await?;
    let mut by_source: BTreeMap<Uuid, Vec<ProviderItem>> = BTreeMap::new();
    for (s, _, _, it, _) in load_items(st, user, None).await? {
        by_source.entry(s).or_default().push(it);
    }
    let mut out = Vec::new();
    for items in by_source.into_values() {
        for e in assemble(items) {
            out.extend(e.occurrences(from, to, tz, persona));
        }
    }
    Ok(out)
}

/// Rafraîchit les connexions gérées périmées ou signalées avant une lecture (délai borné).
pub async fn refresh_stale(st: &AppState, user: Uuid) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let ids: Vec<Uuid> = sqlx::query_scalar("select connection_id from calendar_connections where user_id = $1 and managed and health not in ('revoked', 'no_access') and (dirty or last_sync_at_ms is null or last_sync_at_ms < $2)")
        .bind(user)
        .bind(now - st.calsync.settings.sync_interval_ms)
        .fetch_all(&st.db)
        .await?;
    for id in ids {
        let _ = tokio::time::timeout(Duration::from_secs(20), sync_connection(st, id)).await;
    }
    Ok(())
}

// ------------------------------------------------------------------------------- routes

/// Routeur (s'ajoute à celui de `calendar.rs`).
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/calendar/sync", post(sync_now))
        .route("/v1/calendar/changes", get(changes))
        .route("/v1/calendar/ics-subscriptions", get(ics::list).post(ics::subscribe))
        .route("/v1/calendar/ics-subscriptions/{id}", delete(ics::unsubscribe))
        .route("/v1/calendar/webhooks/google", post(google::webhook))
        .route("/v1/calendar/webhooks/microsoft", post(microsoft::webhook))
        .route("/v1/calendar/syllabus/extract", post(syllabus::extract).layer(axum::extract::DefaultBodyLimit::max(20 << 20)))
}

/// « Synchroniser le calendrier » : toutes les sources, tout de suite.
async fn sync_now(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let conns: Vec<(Uuid, String)> = sqlx::query_as("select connection_id, provider from calendar_connections where user_id = $1 and managed").bind(user.user_id).fetch_all(&st.db).await?;
    let mut results = Vec::new();
    for (id, provider) in conns {
        let r = tokio::time::timeout(Duration::from_secs(30), sync_connection(&st, id)).await.unwrap_or_else(|_| Err(SyncError::Other("délai dépassé".into())));
        results.push(json!({ "source_id": id, "provider": provider, "ok": r.is_ok(), "changed": r.as_ref().ok(), "error": r.as_ref().err().map(|e| e.to_string()) }));
    }
    let subs: Vec<Uuid> = sqlx::query_scalar("select subscription_id from calendar_ics_subscriptions where user_id = $1").bind(user.user_id).fetch_all(&st.db).await?;
    for id in subs {
        let r = ics::poll(&st, id, true).await;
        results.push(json!({ "source_id": id, "provider": "ics", "ok": r.is_ok(), "changed": r.as_ref().ok(), "error": r.as_ref().err().map(|e| e.to_string()) }));
    }
    st.calendar_cache.0.remove(&user.user_id);
    let seq: i64 = sqlx::query_scalar("select seq from calendar_seq where user_id = $1").bind(user.user_id).fetch_optional(&st.db).await?.unwrap_or(0);
    let ok = results.iter().all(|r| r["ok"] == true);
    Ok(Json(json!({ "ok": ok, "seq": seq, "sources": results })))
}

#[derive(Deserialize)]
struct ChangesQuery {
    #[serde(default)]
    since: i64,
}

/// Journal des séries modifiées depuis `since` (événements bruts, exceptions fusionnées).
async fn changes(State(st): State<AppState>, user: AuthUser, Query(q): Query<ChangesQuery>) -> ApiResult<Json<Value>> {
    let (seq, floor): (i64, i64) = sqlx::query_as("select seq, floor from calendar_seq where user_id = $1").bind(user.user_id).fetch_optional(&st.db).await?.unwrap_or((0, 0));
    let full = q.since <= 0 || q.since < floor || q.since > seq;
    let roots: Vec<(Uuid, String)> = if full {
        sqlx::query_as("select distinct source_id, root_id from calendar_items where user_id = $1 and not deleted").bind(user.user_id).fetch_all(&st.db).await?
    } else {
        sqlx::query_as("select distinct source_id, root_id from calendar_items where user_id = $1 and seq > $2").bind(user.user_id).bind(q.since).fetch_all(&st.db).await?
    };
    let rows = load_items(&st, user.user_id, Some(&roots)).await?;
    let mut groups: BTreeMap<(Uuid, String), (String, Vec<(ProviderItem, bool)>)> = BTreeMap::new();
    for (s, p, root, it, del) in rows {
        groups.entry((s, root)).or_insert_with(|| (p, Vec::new())).1.push((it, del));
    }
    let mut upserts = Vec::new();
    let mut removals = Vec::new();
    for ((source, root), (provider, items)) in groups {
        let key = |id: &str| format!("{provider}:{source}:{id}");
        let alive: Vec<ProviderItem> = items.iter().filter(|(_, d)| !d).map(|(i, _)| i.clone()).collect();
        let exception_ids: Vec<String> = items.iter().filter(|(i, _)| matches!(i, ProviderItem::Exception { .. })).map(|(i, _)| i.item_id().to_string()).collect();
        let has_master = alive.iter().any(|i| matches!(i, ProviderItem::Event { event } if event.uid == root));
        for e in assemble(alive) {
            upserts.push(json!({ "key": key(&e.uid), "event": e }));
        }
        if !full {
            if has_master {
                removals.extend(exception_ids.iter().map(|id| key(id)));
            } else {
                removals.push(key(&root));
            }
        }
    }
    let up_keys: BTreeSet<String> = upserts.iter().filter_map(|u| u["key"].as_str().map(str::to_string)).collect();
    removals.retain(|k| !up_keys.contains(k));
    removals.sort();
    removals.dedup();
    Ok(Json(json!({ "seq": seq, "full": full, "upserts": upserts, "removals": removals })))
}

// ------------------------------------------------------------------------------- tâche de fond

/// Boucle de fond : connexions signalées ou périmées, canaux à renouveler, flux ICS dus,
/// purge des pierres tombales (30 jours).
pub fn spawn_background(st: &AppState) {
    let tick = st.calsync.settings.background_tick_ms;
    if tick == 0 {
        return;
    }
    let st = st.clone();
    tokio::spawn(async move {
        let mut t = tokio::time::interval(Duration::from_millis(tick));
        loop {
            t.tick().await;
            if st.draining.load(Ordering::Relaxed) {
                break;
            }
            if let Err(e) = background_pass(&st).await {
                tracing::warn!(error = ?e, "calendrier : passe de fond en échec");
            }
        }
    });
}

/// Une passe de la boucle de fond (exposée pour les tests).
pub async fn background_pass(st: &AppState) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let s = &st.calsync.settings;
    let due: Vec<Uuid> = sqlx::query_scalar(
        "select connection_id from calendar_connections where managed and health not in ('revoked', 'no_access') and (dirty or last_sync_at_ms is null or last_sync_at_ms < $1) order by last_sync_at_ms nulls first limit 50",
    )
    .bind(now - s.sync_interval_ms.max(60_000) * 3)
    .fetch_all(&st.db)
    .await?;
    for id in due {
        let _ = tokio::time::timeout(Duration::from_secs(60), sync_connection(st, id)).await;
    }
    if s.webhook_base.is_some() {
        let renew: Vec<Uuid> = sqlx::query_scalar(
            "select connection_id from calendar_connections where managed and health = 'healthy' and (push_expires_at_ms is null or push_expires_at_ms < $1) limit 50",
        )
        .bind(now + 86_400_000)
        .fetch_all(&st.db)
        .await?;
        for id in renew {
            if let Err(e) = ensure_push(st, id).await {
                tracing::warn!(error = %e, "canal de notification non renouvelé");
            }
        }
    }
    let subs: Vec<Uuid> = sqlx::query_scalar("select subscription_id from calendar_ics_subscriptions where next_fetch_at_ms <= $1 order by next_fetch_at_ms limit 50").bind(now).fetch_all(&st.db).await?;
    for id in subs {
        let _ = ics::poll(st, id, false).await;
    }
    // Pierres tombales de plus de 30 jours : purgées, le plancher du journal avance.
    let cutoff = now - 30 * 86_400_000;
    let users: Vec<(Uuid, i64)> = sqlx::query_as("delete from calendar_items where deleted and updated_at_ms < $1 returning user_id, seq").bind(cutoff).fetch_all(&st.db).await?;
    let mut floors: BTreeMap<Uuid, i64> = BTreeMap::new();
    for (u, s) in users {
        let f = floors.entry(u).or_default();
        *f = (*f).max(s);
    }
    for (u, f) in floors {
        sqlx::query("update calendar_seq set floor = greatest(floor, $2) where user_id = $1").bind(u).bind(f).execute(&st.db).await?;
    }
    sqlx::query("delete from syllabus_extractions where created_at_ms < $1").bind(now - 86_400_000).execute(&st.db).await?;
    Ok(())
}

/// Requête HTTP authentifiée vers un fournisseur, avec un nouvel essai après rafraîchissement du
/// jeton sur 401.
pub(crate) async fn provider_json(st: &AppState, conn: &Conn, token: &mut String, build: &(dyn Fn(&str) -> reqwest::RequestBuilder + Send + Sync)) -> Result<(u16, Value), SyncError> {
    for attempt in 0..2 {
        let r = build(token).send().await?;
        let status = r.status().as_u16();
        if status == 401 && attempt == 0 {
            *token = oauth::access_token(st, conn, true).await?;
            continue;
        }
        let v: Value = if status == 204 { Value::Null } else { r.json().await.unwrap_or(Value::Null) };
        return Ok((status, v));
    }
    Err(SyncError::Revoked)
}


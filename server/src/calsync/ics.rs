//! Flux ICS interrogés par le serveur (api-serveur §16 : « le serveur ne stocke que l'URL
//! chiffrée »). Règles de l'écran 49 §4.3 (`nb_calendar::ics`) : URL normalisée en https,
//! 5 redirections au plus (chacune revérifiée), 20 s, 5 Mo ; page HTML → `not_a_calendar`.
//!
//! Protection SSRF : seules les adresses publiques sont contactées (bouclage, réseaux privés,
//! lien local, CGNAT, multidiffusion et adresses réservées refusés), et la connexion est épinglée
//! sur l'adresse vérifiée (pas de seconde résolution DNS).

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use futures::StreamExt;
use nb_calendar::ics::{check_fetched, normalize_url, IcsError, FETCH_POLICY};
use nb_calendar::providers::ProviderItem;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{announce, apply_items, drop_source, sweep_missing, SyncError};
use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::{decrypt, encrypt, new_id, JsonBody};
use crate::AppState;

/// Nombre maximal de flux par utilisateur (l'interface n'en connecte qu'un à la fois).
const MAX_SUBSCRIPTIONS: i64 = 5;

/// Adresse publique (contactable sans risque SSRF).
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            !(v.is_loopback()
                || v.is_private()
                || v.is_link_local()
                || v.is_broadcast()
                || v.is_documentation()
                || v.is_unspecified()
                || v.is_multicast()
                || o[0] == 0
                || (o[0] == 100 && (64..128).contains(&o[1]))
                || (o[0] == 192 && o[1] == 0 && o[2] == 0)
                || (o[0] == 198 && (18..20).contains(&o[1]))
                || o[0] >= 240)
        }
        IpAddr::V6(v) => {
            if let Some(v4) = v.to_ipv4_mapped() {
                return is_public(IpAddr::V4(v4));
            }
            let seg = v.segments();
            !(v.is_loopback() || v.is_unspecified() || v.is_multicast() || (seg[0] & 0xfe00) == 0xfc00 || (seg[0] & 0xffc0) == 0xfe80 || seg[0] == 0x2001 && seg[1] == 0xdb8)
        }
    }
}

/// Résultat d'une récupération.
pub enum Fetched {
    /// `304 Not Modified`.
    NotModified,
    /// Corps et validateurs.
    Body {
        /// Statut HTTP.
        status: u16,
        /// Type de contenu.
        content_type: Option<String>,
        /// Corps.
        body: Vec<u8>,
        /// `ETag`.
        etag: Option<String>,
        /// `Last-Modified`.
        last_modified: Option<String>,
    },
}

/// Erreur de récupération (`calendarLinkConnectFailed` sauf mention).
#[derive(Debug)]
pub enum FetchError {
    /// URL ou redirection refusée.
    Refused(String),
    /// Trop gros.
    TooLarge,
    /// Réseau, délai.
    Network(String),
}

impl std::fmt::Display for FetchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FetchError::Refused(m) => write!(f, "refusé : {m}"),
            FetchError::TooLarge => f.write_str("flux trop gros"),
            FetchError::Network(m) => write!(f, "réseau : {m}"),
        }
    }
}

/// Récupère un flux en suivant au plus 5 redirections, chaque saut vérifié et épinglé.
pub async fn fetch(st: &AppState, url: &str, etag: Option<&str>, last_modified: Option<&str>) -> Result<Fetched, FetchError> {
    let s = &st.calsync.settings;
    let deadline = tokio::time::Instant::now() + Duration::from_millis(FETCH_POLICY.timeout_ms);
    let mut current = url::Url::parse(url).map_err(|e| FetchError::Refused(e.to_string()))?;
    for _ in 0..=FETCH_POLICY.max_redirects {
        match current.scheme() {
            "https" => {}
            "http" if s.ics_allow_http => {}
            _ => return Err(FetchError::Refused("https requis".into())),
        }
        let host = current.host_str().ok_or_else(|| FetchError::Refused("hôte absent".into()))?.to_string();
        let port = current.port_or_known_default().unwrap_or(443);
        let addrs: Vec<SocketAddr> = match host.trim_matches(['[', ']']).parse::<IpAddr>() {
            Ok(ip) => vec![SocketAddr::new(ip, port)],
            Err(_) => tokio::time::timeout_at(deadline, tokio::net::lookup_host((host.as_str(), port)))
                .await
                .map_err(|_| FetchError::Network("délai DNS".into()))?
                .map_err(|e| FetchError::Network(e.to_string()))?
                .collect(),
        };
        let addr = addrs.into_iter().find(|a| s.ics_allow_private || is_public(a.ip())).ok_or_else(|| FetchError::Refused("adresse non publique".into()))?;
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .resolve(&host, addr)
            .user_agent(concat!("dowze-note-server/", env!("CARGO_PKG_VERSION"), " (calendar)"))
            .connect_timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| FetchError::Network(e.to_string()))?;
        let mut rq = client.get(current.clone()).header("accept", "text/calendar, text/plain;q=0.8, */*;q=0.5");
        if let Some(e) = etag {
            rq = rq.header("if-none-match", e);
        }
        if let Some(l) = last_modified {
            rq = rq.header("if-modified-since", l);
        }
        let resp = tokio::time::timeout_at(deadline, rq.send()).await.map_err(|_| FetchError::Network("délai dépassé".into()))?.map_err(|e| FetchError::Network(e.to_string()))?;
        let status = resp.status();
        if status.is_redirection() && status != reqwest::StatusCode::NOT_MODIFIED {
            let loc = resp.headers().get("location").and_then(|v| v.to_str().ok()).ok_or_else(|| FetchError::Refused("redirection sans destination".into()))?;
            current = current.join(loc).map_err(|e| FetchError::Refused(e.to_string()))?;
            if current.scheme() == "webcal" {
                current = url::Url::parse(&current.as_str().replacen("webcal", "https", 1)).map_err(|e| FetchError::Refused(e.to_string()))?;
            }
            continue;
        }
        if status == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(Fetched::NotModified);
        }
        let header = |k: &str| resp.headers().get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
        let (content_type, etag, last_modified) = (header("content-type"), header("etag"), header("last-modified"));
        if resp.content_length().is_some_and(|l| l as usize > FETCH_POLICY.max_bytes) {
            return Err(FetchError::TooLarge);
        }
        let mut body = Vec::new();
        let mut stream = resp.bytes_stream();
        loop {
            let next = tokio::time::timeout_at(deadline, stream.next()).await.map_err(|_| FetchError::Network("délai dépassé".into()))?;
            match next {
                Some(Ok(chunk)) => {
                    body.extend_from_slice(&chunk);
                    if body.len() > FETCH_POLICY.max_bytes {
                        return Err(FetchError::TooLarge);
                    }
                }
                Some(Err(e)) => return Err(FetchError::Network(e.to_string())),
                None => break,
            }
        }
        return Ok(Fetched::Body { status: status.as_u16(), content_type, body, etag, last_modified });
    }
    Err(FetchError::Refused("trop de redirections".into()))
}

fn ics_error(e: IcsError) -> ApiError {
    match e {
        IcsError::InvalidUrl => ApiError::new(StatusCode::BAD_REQUEST, "invalid_url", "URL de calendrier invalide"),
        IcsError::NotACalendar => ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "not_a_calendar", "le lien ouvre une page, pas un calendrier"),
        IcsError::TooLarge => ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "calendar_too_large", "flux trop gros"),
        IcsError::FetchFailed { status } => ApiError::new(StatusCode::BAD_GATEWAY, "calendar_fetch_failed", format!("récupération impossible ({status:?})")),
    }
}

fn fetch_error(e: FetchError) -> ApiError {
    match e {
        FetchError::Refused(_) => ics_error(IcsError::InvalidUrl),
        FetchError::TooLarge => ics_error(IcsError::TooLarge),
        FetchError::Network(_) => ics_error(IcsError::FetchFailed { status: None }),
    }
}

/// Remplace les éléments d'un flux par ceux du calendrier lu.
async fn store(st: &AppState, user: Uuid, sub: Uuid, cal: &nb_calendar::ics::IcsCalendar) -> Result<u64, SyncError> {
    let keep: BTreeSet<String> = cal.events.iter().map(|e| e.uid.clone()).collect();
    let items: Vec<ProviderItem> = cal.events.iter().cloned().map(|event| ProviderItem::Event { event }).collect();
    let mut n = apply_items(st, user, sub, "ics", items).await?;
    n += sweep_missing(st, user, sub, &keep).await?;
    Ok(n)
}

/// Corps de `POST /v1/calendar/ics-subscriptions`.
#[derive(Deserialize)]
pub struct SubscribeBody {
    /// URL saisie.
    pub url: String,
}

/// `GET /v1/calendar/ics-subscriptions`.
pub async fn list(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, String, Option<String>, String, i32, Option<i64>)> =
        sqlx::query_as("select subscription_id, host, name, health, event_count, last_fetched_at_ms from calendar_ics_subscriptions where user_id = $1 order by created_at_ms").bind(user.user_id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "subscription_id": r.0, "host": r.1, "name": r.2, "health": r.3, "event_count": r.4, "last_fetched_at_ms": r.5 })).collect::<Vec<_>>() })))
}

/// `POST /v1/calendar/ics-subscriptions {url}` : normalise, récupère et valide tout de suite
/// (erreurs `invalid_url`, `not_a_calendar`, `calendar_too_large`, `calendar_fetch_failed`),
/// puis enregistre l'URL chiffrée. Un même flux n'est enregistré qu'une fois.
pub async fn subscribe(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<SubscribeBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    let n = normalize_url(&b.url).map_err(ics_error)?;
    let url = if st.calsync.settings.ics_allow_http && b.url.trim().starts_with("http://") { b.url.trim().to_string() } else { n.url.clone() };
    let count: i64 = sqlx::query_scalar("select count(*) from calendar_ics_subscriptions where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    if count >= MAX_SUBSCRIPTIONS {
        return Err(ApiError::new(StatusCode::CONFLICT, "too_many_calendars", "trop de flux ICS"));
    }
    let (body, ct, etag, lm) = match fetch(&st, &url, None, None).await.map_err(fetch_error)? {
        Fetched::Body { status, content_type, body, etag, last_modified } => {
            if !(200..300).contains(&status) {
                return Err(ics_error(IcsError::FetchFailed { status: Some(status) }));
            }
            (body, content_type, etag, last_modified)
        }
        Fetched::NotModified => return Err(ics_error(IcsError::FetchFailed { status: Some(304) })),
    };
    let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let cal = check_fetched(200, ct.as_deref(), &body, &[email]).map_err(ics_error)?;
    let id = new_id();
    let now = st.clock.now_ms();
    sqlx::query(
        "insert into calendar_ics_subscriptions (subscription_id, user_id, url_enc, host, name, etag, last_modified, content_hash, health, event_count, last_fetched_at_ms, next_fetch_at_ms, created_at_ms)
         values ($1,$2,$3,$4,$5,$6,$7,$8,'healthy',$9,$10,$11,$10)",
    )
    .bind(id)
    .bind(user.user_id)
    .bind(encrypt(&st.cfg.data_key, url.as_bytes()))
    .bind(&n.host)
    .bind(&cal.name)
    .bind(etag)
    .bind(lm)
    .bind(hex::encode(Sha256::digest(&body)))
    .bind(cal.events.len() as i32)
    .bind(now)
    .bind(now + st.calsync.settings.ics_poll_interval_ms)
    .execute(&st.db)
    .await?;
    if store(&st, user.user_id, id, &cal).await.map_err(|e| ApiError::internal(e.to_string()))? > 0 {
        announce(&st, user.user_id).await;
    }
    Ok((StatusCode::CREATED, Json(json!({ "subscription_id": id, "host": n.host, "name": cal.name, "health": "healthy", "event_count": cal.events.len(), "last_fetched_at_ms": now }))))
}

/// `DELETE /v1/calendar/ics-subscriptions/{id}`.
pub async fn unsubscribe(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    let r = sqlx::query("delete from calendar_ics_subscriptions where subscription_id = $1 and user_id = $2").bind(id).bind(user.user_id).execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    if drop_source(&st, user.user_id, id).await.map_err(|e| ApiError::internal(e.to_string()))? > 0 {
        announce(&st, user.user_id).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Interroge un flux (`force` : sans validateurs `ETag` / `Last-Modified`). Renvoie le nombre de
/// changements.
pub async fn poll(st: &AppState, id: Uuid, force: bool) -> Result<u64, SyncError> {
    let lock = st.calsync.lock(id);
    let _g = lock.lock().await;
    let row: Option<(Uuid, Vec<u8>, Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("select user_id, url_enc, etag, last_modified, content_hash from calendar_ics_subscriptions where subscription_id = $1").bind(id).fetch_optional(&st.db).await?;
    let Some((user, url_enc, etag, lm, hash)) = row else { return Ok(0) };
    let url = decrypt(&st.cfg.data_key, &url_enc).map(|b| String::from_utf8_lossy(&b).into_owned()).ok_or_else(|| SyncError::Other("URL illisible".into()))?;
    let now = st.clock.now_ms();
    let next = now + st.calsync.settings.ics_poll_interval_ms;
    let r = fetch(st, &url, if force { None } else { etag.as_deref() }, if force { None } else { lm.as_deref() }).await;
    let result = match r {
        Ok(Fetched::NotModified) => Ok(0),
        Ok(Fetched::Body { status, content_type, body, etag, last_modified }) => {
            let h = hex::encode(Sha256::digest(&body));
            if (200..300).contains(&status) && hash.as_deref() == Some(h.as_str()) {
                Ok(0)
            } else {
                let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user).fetch_one(&st.db).await?;
                match check_fetched(status, content_type.as_deref(), &body, &[email]) {
                    Ok(cal) => {
                        let n = store(st, user, id, &cal).await?;
                        sqlx::query("update calendar_ics_subscriptions set etag = $2, last_modified = $3, content_hash = $4, name = coalesce($5, name), event_count = $6 where subscription_id = $1")
                            .bind(id)
                            .bind(etag)
                            .bind(last_modified)
                            .bind(&h)
                            .bind(&cal.name)
                            .bind(cal.events.len() as i32)
                            .execute(&st.db)
                            .await?;
                        Ok(n)
                    }
                    Err(e) => Err(SyncError::Other(format!("{e:?}"))),
                }
            }
        }
        Err(e) => Err(SyncError::Other(e.to_string())),
    };
    let health = if result.is_ok() { "healthy" } else { "fetch_failing" };
    sqlx::query("update calendar_ics_subscriptions set health = $2, last_fetched_at_ms = case when $2 = 'healthy' then $3 else last_fetched_at_ms end, next_fetch_at_ms = $4 where subscription_id = $1")
        .bind(id)
        .bind(health)
        .bind(now)
        .bind(next)
        .execute(&st.db)
        .await?;
    if matches!(result, Ok(n) if n > 0) {
        announce(st, user).await;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::is_public;

    #[test]
    fn ssrf_filter() {
        for bad in ["127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "fd00::1", "fe80::1", "::ffff:127.0.0.1"] {
            assert!(!is_public(bad.parse().unwrap()), "{bad}");
        }
        for good in ["8.8.8.8", "2606:4700::1111", "151.101.1.1"] {
            assert!(is_public(good.parse().unwrap()), "{good}");
        }
    }
}

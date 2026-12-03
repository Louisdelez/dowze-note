//! Calendrier (§16) : connexions Google / Microsoft (OAuth, jeton de rafraîchissement chiffré
//! AES-GCM), agrégation des événements avec cache de 5 min, liens événement → note et série →
//! dossier, événements créés dans Dowze Note.
//!
//! Fournisseurs derrière [`CalendarProvider`] : Google Calendar et Microsoft Graph (appels REST,
//! non testés contre les services réels) et un fournisseur factice (`fake`) pour les tests.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::{Form, Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::routes::{complete_federated, start_federated, AppOAuth, CallbackParams};
use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::{decrypt, encrypt, new_id, JsonBody};
use crate::AppState;

/// Événement normalisé.
#[derive(Clone, Debug, serde::Serialize)]
pub struct CalEvent {
    /// Clé stable.
    pub event_key: String,
    /// Série récurrente.
    pub series_key: Option<String>,
    /// Titre.
    pub title: String,
    /// Début.
    pub start_ms: i64,
    /// Fin.
    pub end_ms: i64,
    /// Journée entière.
    pub all_day: bool,
    /// Participants.
    pub attendees_count: u32,
    /// Ma réponse.
    pub my_response: String,
    /// Lieu.
    pub location: Option<String>,
    /// Lien de visioconférence.
    pub join_url: Option<String>,
    /// Catégorie (`course`, `exam`, `deadline`, `meeting`, `other`) quand elle est connue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

impl From<nb_calendar::Occurrence> for CalEvent {
    fn from(o: nb_calendar::Occurrence) -> Self {
        let kind = serde_json::to_value(o.kind).ok().and_then(|v| v.as_str().map(str::to_string));
        CalEvent {
            event_key: o.event_key,
            series_key: o.series_key,
            title: o.title,
            start_ms: o.start_ms,
            end_ms: o.end_ms,
            all_day: o.all_day,
            attendees_count: o.attendees_count,
            my_response: o.my_response,
            location: o.location,
            join_url: o.join_url,
            kind,
        }
    }
}

/// Fournisseur de calendrier.
#[async_trait]
pub trait CalendarProvider: Send + Sync + 'static {
    /// Portées OAuth.
    fn scopes(&self) -> &'static str;
    /// Événements entre deux instants.
    async fn events(&self, access_token: &str, from_ms: i64, to_ms: i64) -> anyhow::Result<Vec<CalEvent>>;
}

fn rfc3339(ms: i64) -> String {
    // Format minimal UTC sans dépendance de date.
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn parse_time(s: &str) -> Option<i64> {
    // AAAA-MM-JJ[THH:MM:SS[.fff](Z|±HH:MM)]
    let (date, time) = s.split_once('T').unwrap_or((s, "00:00:00Z"));
    let mut it = date.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    let (t, off) = match time.find(['Z', '+', '-']) {
        Some(i) => (&time[..i], &time[i..]),
        None => (time, "Z"),
    };
    let mut tp = t.split(':');
    let h: i64 = tp.next()?.parse().ok()?;
    let mi: i64 = tp.next().unwrap_or("0").parse().ok()?;
    let sec: f64 = tp.next().unwrap_or("0").parse().ok()?;
    let offset_min = if off == "Z" || off.is_empty() {
        0
    } else {
        let sign = if off.starts_with('-') { -1 } else { 1 };
        let mut op = off[1..].split(':');
        sign * (op.next()?.parse::<i64>().ok()? * 60 + op.next().unwrap_or("0").parse::<i64>().ok()?)
    };
    let yy = if m <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(((days * 86_400 + h * 3600 + mi * 60 - offset_min * 60) as f64 * 1000.0 + sec * 1000.0) as i64)
}

/// Google Calendar.
pub struct GoogleCalendar(pub reqwest::Client);

#[async_trait]
impl CalendarProvider for GoogleCalendar {
    fn scopes(&self) -> &'static str {
        "openid email https://www.googleapis.com/auth/calendar.readonly"
    }
    async fn events(&self, token: &str, from_ms: i64, to_ms: i64) -> anyhow::Result<Vec<CalEvent>> {
        let v: Value = self
            .0
            .get("https://www.googleapis.com/calendar/v3/calendars/primary/events")
            .bearer_auth(token)
            .query(&[("timeMin", rfc3339(from_ms)), ("timeMax", rfc3339(to_ms)), ("singleEvents", "true".into()), ("maxResults", "250".into())])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(v["items"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|e| {
                let all_day = e["start"]["date"].is_string();
                let st = e["start"]["dateTime"].as_str().or(e["start"]["date"].as_str()).and_then(parse_time).unwrap_or(0);
                let en = e["end"]["dateTime"].as_str().or(e["end"]["date"].as_str()).and_then(parse_time).unwrap_or(st);
                let me = e["attendees"].as_array().and_then(|a| a.iter().find(|x| x["self"] == true)).and_then(|x| x["responseStatus"].as_str()).unwrap_or("accepted");
                CalEvent {
                    event_key: format!("google:{}", e["id"].as_str().unwrap_or("")),
                    series_key: e["recurringEventId"].as_str().map(|s| format!("google:{s}")),
                    title: e["summary"].as_str().unwrap_or("").into(),
                    start_ms: st,
                    end_ms: en,
                    all_day,
                    attendees_count: e["attendees"].as_array().map(|a| a.len() as u32).unwrap_or(0),
                    my_response: me.into(),
                    location: e["location"].as_str().map(String::from),
                    join_url: e["hangoutLink"].as_str().map(String::from),
                    kind: None,
                }
            })
            .collect())
    }
}

/// Microsoft Graph.
pub struct MicrosoftCalendar(pub reqwest::Client);

#[async_trait]
impl CalendarProvider for MicrosoftCalendar {
    fn scopes(&self) -> &'static str {
        "openid email offline_access Calendars.Read"
    }
    async fn events(&self, token: &str, from_ms: i64, to_ms: i64) -> anyhow::Result<Vec<CalEvent>> {
        let v: Value = self
            .0
            .get("https://graph.microsoft.com/v1.0/me/calendarView")
            .bearer_auth(token)
            .header("Prefer", "outlook.timezone=\"UTC\"")
            .query(&[("startDateTime", rfc3339(from_ms)), ("endDateTime", rfc3339(to_ms)), ("$top", "250".into())])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(v["value"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|e| {
                let st = e["start"]["dateTime"].as_str().map(|s| format!("{s}Z")).and_then(|s| parse_time(&s)).unwrap_or(0);
                let en = e["end"]["dateTime"].as_str().map(|s| format!("{s}Z")).and_then(|s| parse_time(&s)).unwrap_or(st);
                CalEvent {
                    event_key: format!("microsoft:{}", e["id"].as_str().unwrap_or("")),
                    series_key: e["seriesMasterId"].as_str().map(|s| format!("microsoft:{s}")),
                    title: e["subject"].as_str().unwrap_or("").into(),
                    start_ms: st,
                    end_ms: en,
                    all_day: e["isAllDay"].as_bool().unwrap_or(false),
                    attendees_count: e["attendees"].as_array().map(|a| a.len() as u32).unwrap_or(0),
                    my_response: e["responseStatus"]["response"].as_str().unwrap_or("none").into(),
                    location: e["location"]["displayName"].as_str().filter(|s| !s.is_empty()).map(String::from),
                    join_url: e["onlineMeeting"]["joinUrl"].as_str().map(String::from),
                    kind: None,
                }
            })
            .collect())
    }
}

/// Fournisseur factice : deux événements fixes par jour.
pub struct FakeCalendar;

#[async_trait]
impl CalendarProvider for FakeCalendar {
    fn scopes(&self) -> &'static str {
        "fake"
    }
    async fn events(&self, _token: &str, from_ms: i64, to_ms: i64) -> anyhow::Result<Vec<CalEvent>> {
        let day = 86_400_000;
        let mut out = Vec::new();
        let mut d = from_ms.div_euclid(day) * day;
        while d < to_ms {
            out.push(CalEvent {
                event_key: format!("fake:{d}"),
                series_key: Some("fake:cours".into()),
                title: "Cours de démonstration".into(),
                start_ms: d + 9 * 3_600_000,
                end_ms: d + 10 * 3_600_000,
                all_day: false,
                attendees_count: 1,
                my_response: "accepted".into(),
                location: None,
                join_url: None,
                kind: None,
            });
            d += day;
        }
        Ok(out.into_iter().filter(|e| e.end_ms > from_ms && e.start_ms < to_ms).collect())
    }
}

/// Registre des fournisseurs.
#[derive(Default, Clone)]
pub struct CalendarProviders {
    /// Par nom.
    pub map: HashMap<String, Arc<dyn CalendarProvider>>,
}

type EventsCache = DashMap<Uuid, (i64, i64, i64, Vec<CalEvent>)>;

/// Cache des événements (5 min par utilisateur et intervalle).
#[derive(Default)]
pub struct CalendarCache(pub EventsCache);

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/calendar/connections", get(connections))
        .route("/v1/calendar/connections/{provider}/start", post(start))
        .route("/v1/calendar/connections/{provider}/callback", get(callback_get).post(callback_post))
        .route("/v1/calendar/connections/{id}", delete(remove))
        .route("/v1/calendar/events", get(events))
        .route("/v1/calendar/links", get(links))
        .route("/v1/calendar/links/events/{key}", put(link_event).delete(unlink_event))
        .route("/v1/calendar/links/series/{key}", put(link_series).delete(unlink_series))
        .route("/v1/calendar/manual-events", get(manual_list).post(manual_create))
        .route("/v1/calendar/manual-events/{id}", patch(manual_update).delete(manual_delete))
}

async fn check_allowed(st: &AppState, user: Uuid) -> ApiResult<()> {
    let ent = crate::entitlements::load(st, user).await?;
    if let Some(org) = ent.org_id {
        let allowed: Option<bool> = sqlx::query_scalar("select (controls->>'calendar')::boolean from orgs where org_id = $1").bind(org).fetch_one(&st.db).await?;
        if allowed == Some(false) {
            return Err(ApiError::new(StatusCode::FORBIDDEN, "blocked_by_org", "calendrier désactivé par l'organisation"));
        }
    }
    Ok(())
}

async fn connections(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, String, String, String, String, i64, Option<i64>, bool)> = sqlx::query_as(
        "select connection_id, provider, account_email, health, scopes, created_at_ms, last_sync_at_ms, push_channel_id is not null from calendar_connections where user_id = $1 order by created_at_ms",
    )
    .bind(user.user_id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "connection_id": r.0, "provider": r.1, "account_email": r.2, "health": r.3, "scopes": r.4, "created_at_ms": r.5, "last_sync_at_ms": r.6, "push_active": r.7 })).collect::<Vec<_>>() })))
}

#[derive(Deserialize)]
struct StartBody {
    return_to: Option<String>,
}

async fn start(State(st): State<AppState>, user: AuthUser, Path(provider): Path<String>, JsonBody(b): JsonBody<StartBody>) -> ApiResult<Json<Value>> {
    check_allowed(&st, user.user_id).await?;
    // Phase 5 : connexion OAuth propre au calendrier (synchronisation incrémentale).
    if st.calsync.settings.oauth(&provider).is_some() {
        return crate::calsync::oauth::start(&st, user.user_id, &provider, b.return_to).await;
    }
    let p = st.calendar.map.get(&provider).cloned().ok_or_else(ApiError::not_found)?;
    if provider == "fake" {
        // Pas de parcours OAuth : la connexion est créée immédiatement.
        let id = new_id();
        sqlx::query("insert into calendar_connections (connection_id, user_id, provider, account_email, scopes, refresh_token_enc, created_at_ms) values ($1,$2,'fake','demo@example.invalid','fake',$3,$4)")
            .bind(id).bind(user.user_id).bind(encrypt(&st.cfg.data_key, b"fake")).bind(st.clock.now_ms()).execute(&st.db).await?;
        return Ok(Json(json!({ "authorize_url": null, "connection_id": id })));
    }
    let url = start_federated(&st, &provider, "calendar", &AppOAuth::default(), b.return_to, Some(user.user_id), Some(p.scopes())).await?;
    Ok(Json(json!({ "authorize_url": url })))
}

async fn finish(st: AppState, provider: String, p: CallbackParams) -> ApiResult<Response> {
    if st.calsync.settings.oauth(&provider).is_some() {
        return crate::calsync::oauth::finish(&st, &provider, p).await;
    }
    let s = complete_federated(&st, &provider, "calendar", p).await?;
    let user = s.user_id.ok_or_else(|| ApiError::invalid("utilisateur inconnu"))?;
    let refresh = s.identity.refresh_token.clone().ok_or_else(|| ApiError::invalid("jeton de rafraîchissement absent (consentement hors ligne requis)"))?;
    let scopes = st.calendar.map.get(&provider).map(|p| p.scopes()).unwrap_or("");
    sqlx::query("insert into calendar_connections (connection_id, user_id, provider, account_email, scopes, refresh_token_enc, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7)")
        .bind(new_id())
        .bind(user)
        .bind(&provider)
        .bind(s.identity.email.unwrap_or_default())
        .bind(scopes)
        .bind(encrypt(&st.cfg.data_key, refresh.as_bytes()))
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    st.calendar_cache.0.remove(&user);
    let to = s.return_to.filter(|r| st.cfg.oauth_redirect_prefixes.iter().any(|p| r.starts_with(p.as_str()))).unwrap_or_else(|| "dowze-note://calendar-connected".into());
    Ok(Redirect::to(&to).into_response())
}

async fn callback_get(State(st): State<AppState>, Path(provider): Path<String>, Query(p): Query<CallbackParams>) -> ApiResult<Response> {
    finish(st, provider, p).await
}

async fn callback_post(State(st): State<AppState>, Path(provider): Path<String>, Form(p): Form<CallbackParams>) -> ApiResult<Response> {
    finish(st, provider, p).await
}

async fn remove(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    // Canal de notification arrêté, jeton révoqué, événements synchronisés supprimés.
    crate::calsync::on_disconnect(&st, user.user_id, id).await;
    sqlx::query("delete from calendar_connections where connection_id = $1 and user_id = $2").bind(id).bind(user.user_id).execute(&st.db).await?;
    st.calendar_cache.0.remove(&user.user_id);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct RangeQuery {
    from_ms: i64,
    to_ms: i64,
}

async fn events(State(st): State<AppState>, user: AuthUser, Query(q): Query<RangeQuery>) -> ApiResult<Json<Value>> {
    check_allowed(&st, user.user_id).await?;
    if q.to_ms <= q.from_ms || q.to_ms - q.from_ms > 400 * 86_400_000 {
        return Err(ApiError::invalid("intervalle invalide (≤ 400 jours)"));
    }
    let now = st.clock.now_ms();
    // Connexions synchronisées périmées ou signalées : synchronisation avant lecture (le cache est
    // vidé si quelque chose a changé).
    crate::calsync::refresh_stale(&st, user.user_id).await?;
    if let Some(c) = st.calendar_cache.0.get(&user.user_id) {
        if now - c.0 < 300_000 && c.1 == q.from_ms && c.2 == q.to_ms {
            return Ok(Json(json!({ "items": c.3 })));
        }
    }
    let conns: Vec<(Uuid, String, Option<Vec<u8>>)> =
        sqlx::query_as("select connection_id, provider, refresh_token_enc from calendar_connections where user_id = $1 and not managed").bind(user.user_id).fetch_all(&st.db).await?;
    // Sources synchronisées (connexions gérées, flux ICS) : éléments stockés, développés ici.
    let mut all: Vec<CalEvent> = crate::calsync::occurrences(&st, user.user_id, q.from_ms, q.to_ms).await?.into_iter().map(CalEvent::from).collect();
    for (id, provider, enc) in conns {
        let Some(p) = st.calendar.map.get(&provider).cloned() else { continue };
        let refresh = enc.and_then(|e| decrypt(&st.cfg.data_key, &e)).map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
        let access = if provider == "fake" {
            Ok(refresh)
        } else {
            match st.oidc.get(&provider) {
                Some(o) => o.refresh_access(&refresh, now / 1000).await,
                None => Err(anyhow::anyhow!("fournisseur non configuré")),
            }
        };
        let r = match access {
            Ok(tok) => p.events(&tok, q.from_ms, q.to_ms).await,
            Err(e) => Err(e),
        };
        let health = match r {
            Ok(mut ev) => {
                all.append(&mut ev);
                "healthy"
            }
            Err(e) => {
                tracing::warn!(error = %e, provider = %provider, "calendrier indisponible");
                "refresh_failing"
            }
        };
        sqlx::query("update calendar_connections set health = $2 where connection_id = $1").bind(id).bind(health).execute(&st.db).await?;
    }
    // Événements créés dans Dowze Note. Récurrence (règle complète ou raccourci) développée par
    // nb-calendar dans le fuseau propre de l'événement (`tzid`), à défaut celui du compte : une
    // réunion de 09:00 à Zurich reste à 09:00 à Zurich de part et d'autre du changement d'heure,
    // quel que soit le fuseau du compte ou de l'appareil qui la lit.
    let manual: Vec<(Uuid, String, i64, i64, bool, Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("select event_id, title, start_ms, end_ms, all_day, recurrence, rrule, tzid from manual_events where user_id = $1").bind(user.user_id).fetch_all(&st.db).await?;
    let (account_tz, persona) = crate::calsync::user_prefs(&st, user.user_id).await?;
    for (id, title, s, e, all_day, rec, rrule, tzid) in manual {
        let rule = match rec.as_deref() {
            Some("rrule") => rrule.as_deref().and_then(|r| nb_calendar::RRule::parse(r).ok()),
            Some("daily") => nb_calendar::RRule::parse("FREQ=DAILY").ok(),
            Some("weekdays") => nb_calendar::RRule::parse("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR").ok(),
            Some("weekends") => nb_calendar::RRule::parse("FREQ=WEEKLY;BYDAY=SA,SU").ok(),
            Some("weekly") => nb_calendar::RRule::parse("FREQ=WEEKLY").ok(),
            _ => None,
        };
        let Some(rule) = rule else {
            // Événement ponctuel.
            if s < q.to_ms && e.max(s + 1) > q.from_ms {
                all.push(CalEvent {
                    event_key: format!("dowze-note:{id}:{s}"),
                    series_key: None,
                    title: title.clone(),
                    start_ms: s,
                    end_ms: e,
                    all_day,
                    attendees_count: 0,
                    my_response: "accepted".into(),
                    location: None,
                    join_url: None,
                    kind: None,
                });
            }
            continue;
        };
        let event_tz = tzid.as_deref().and_then(nb_calendar::time::resolve_tz).unwrap_or(account_tz);
        let zone = nb_calendar::Zone::Named(event_tz.name().into());
        let mut ev = nb_calendar::Event::new(
            nb_calendar::SourceKind::Manual,
            id.to_string(),
            title.clone(),
            nb_calendar::EventTime::DateTime { local: zone.to_local(s, event_tz), zone: zone.clone() },
            Some(nb_calendar::EventTime::DateTime { local: zone.to_local(e, event_tz), zone }),
        );
        ev.rrule = Some(rule);
        for mut o in ev.occurrences(q.from_ms, q.to_ms, account_tz, persona) {
            o.event_key = format!("dowze-note:{id}:{}", o.start_ms);
            o.series_key = Some(format!("dowze-note:{id}"));
            o.all_day = all_day;
            all.push(o.into());
        }
    }
    all.sort_by_key(|e| e.start_ms);
    st.calendar_cache.0.insert(user.user_id, (now, q.from_ms, q.to_ms, all.clone()));
    Ok(Json(json!({ "items": all })))
}

async fn links(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(String, String, Uuid)> = sqlx::query_as("select kind, key, target_id from calendar_links where user_id = $1").bind(user.user_id).fetch_all(&st.db).await?;
    let notes: Vec<Value> = rows.iter().filter(|r| r.0 == "event").map(|r| json!({ "event_key": r.1, "note_id": r.2 })).collect();
    let folders: Vec<Value> = rows.iter().filter(|r| r.0 == "series").map(|r| json!({ "series_key": r.1, "folder_id": r.2 })).collect();
    Ok(Json(json!({ "notes": notes, "folders": folders })))
}

async fn set_link(st: &AppState, user: Uuid, kind: &str, key: &str, target: Option<Uuid>) -> ApiResult<StatusCode> {
    match target {
        Some(t) => {
            sqlx::query("insert into calendar_links (user_id, kind, key, target_id) values ($1,$2,$3,$4) on conflict (user_id, kind, key) do update set target_id = excluded.target_id")
                .bind(user).bind(kind).bind(key).bind(t).execute(&st.db).await?;
        }
        None => {
            sqlx::query("delete from calendar_links where user_id = $1 and kind = $2 and key = $3").bind(user).bind(kind).bind(key).execute(&st.db).await?;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct NoteLink {
    note_id: Uuid,
}

#[derive(Deserialize)]
struct FolderLink {
    folder_id: Uuid,
}

async fn link_event(State(st): State<AppState>, user: AuthUser, Path(key): Path<String>, JsonBody(b): JsonBody<NoteLink>) -> ApiResult<StatusCode> {
    crate::library::require_note_role(&st.db, user.user_id, b.note_id, crate::util::Role::Viewer).await?;
    set_link(&st, user.user_id, "event", &key, Some(b.note_id)).await
}
async fn unlink_event(State(st): State<AppState>, user: AuthUser, Path(key): Path<String>) -> ApiResult<StatusCode> {
    set_link(&st, user.user_id, "event", &key, None).await
}
async fn link_series(State(st): State<AppState>, user: AuthUser, Path(key): Path<String>, JsonBody(b): JsonBody<FolderLink>) -> ApiResult<StatusCode> {
    set_link(&st, user.user_id, "series", &key, Some(b.folder_id)).await
}
async fn unlink_series(State(st): State<AppState>, user: AuthUser, Path(key): Path<String>) -> ApiResult<StatusCode> {
    set_link(&st, user.user_id, "series", &key, None).await
}

#[derive(Deserialize)]
struct ManualBody {
    title: Option<String>,
    start_ms: Option<i64>,
    end_ms: Option<i64>,
    all_day: Option<bool>,
    recurrence: Option<String>,
    rrule: Option<String>,
    /// Fuseau IANA de l'événement (`Europe/Zurich`) : développement de la récurrence.
    tzid: Option<String>,
}

/// Fuseau IANA validé (nom canonique) ; refus d'un nom inconnu.
fn check_tzid(t: &Option<String>) -> ApiResult<Option<String>> {
    match t.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        None => Ok(None),
        Some(n) => nb_calendar::time::resolve_tz(n).map(|tz| Some(tz.name().to_string())).ok_or_else(|| ApiError::invalid("tzid : fuseau IANA inconnu")),
    }
}

async fn manual_list(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<Value> = sqlx::query_scalar("select to_jsonb(m) - 'user_id' from manual_events m where user_id = $1 order by start_ms").bind(user.user_id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows })))
}

fn check_recurrence(r: &Option<String>) -> ApiResult<()> {
    if r.as_deref().is_some_and(|r| !matches!(r, "daily" | "weekdays" | "weekly" | "weekends" | "rrule")) {
        return Err(ApiError::invalid("recurrence ∈ daily|weekdays|weekly|weekends|rrule"));
    }
    Ok(())
}

async fn manual_create(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ManualBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    check_recurrence(&b.recurrence)?;
    let tzid = check_tzid(&b.tzid)?;
    let (Some(title), Some(s), Some(e)) = (b.title, b.start_ms, b.end_ms) else { return Err(ApiError::invalid("title, start_ms, end_ms requis")) };
    if e < s {
        return Err(ApiError::invalid("end_ms < start_ms"));
    }
    let id = new_id();
    let now = st.clock.now_ms();
    sqlx::query("insert into manual_events (event_id, user_id, title, start_ms, end_ms, all_day, recurrence, rrule, created_at_ms, updated_at_ms, tzid) values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$9,$10)")
        .bind(id).bind(user.user_id).bind(title).bind(s).bind(e).bind(b.all_day.unwrap_or(false)).bind(&b.recurrence).bind(&b.rrule).bind(now).bind(tzid)
        .execute(&st.db).await?;
    // Autres appareils : `notify calendar_changed` (le cache est vidé au passage).
    crate::calsync::announce(&st, user.user_id).await;
    Ok((StatusCode::CREATED, Json(json!({ "event_id": id }))))
}

async fn manual_update(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<ManualBody>) -> ApiResult<StatusCode> {
    check_recurrence(&b.recurrence)?;
    let tzid = check_tzid(&b.tzid)?;
    let r = sqlx::query(
        "update manual_events set title = coalesce($3, title), start_ms = coalesce($4, start_ms), end_ms = coalesce($5, end_ms), all_day = coalesce($6, all_day),
         recurrence = coalesce($7, recurrence), rrule = coalesce($8, rrule), updated_at_ms = $9, tzid = coalesce($10, tzid) where event_id = $1 and user_id = $2",
    )
    .bind(id).bind(user.user_id).bind(b.title).bind(b.start_ms).bind(b.end_ms).bind(b.all_day).bind(b.recurrence).bind(b.rrule).bind(st.clock.now_ms()).bind(tzid)
    .execute(&st.db).await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    crate::calsync::announce(&st, user.user_id).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn manual_delete(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    let r = sqlx::query("delete from manual_events where event_id = $1 and user_id = $2").bind(id).bind(user.user_id).execute(&st.db).await?;
    if r.rows_affected() > 0 {
        crate::calsync::announce(&st, user.user_id).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    #[test]
    fn time_roundtrip() {
        let t = super::parse_time("2026-11-13T09:30:00Z").unwrap();
        assert_eq!(super::rfc3339(t), "2026-11-13T09:30:00Z");
        assert_eq!(super::parse_time("2026-11-13T10:30:00+01:00"), Some(t));
        assert_eq!(super::parse_time("2026-11-13"), super::parse_time("2026-11-13T00:00:00Z"));
    }
}

//! Phase 5 : calendriers synchronisés par le serveur, contre des serveurs Google et Microsoft
//! simulés (aucun compte réel) — OAuth + PKCE, rafraîchissement et rotation des jetons,
//! synchronisation incrémentale (`syncToken`, `410 Gone`, `deltaLink`), canaux de notification et
//! webhooks, journal des changements, déconnexion ; flux ICS (ETag, redirections, SSRF) ;
//! extraction de syllabus par le fournisseur IA factice.

mod common;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Form, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use common::*;
use dowze_note_server::ai::{MockProvider, MockReply};
use dowze_note_server::calsync::OAuthClient;
use parking_lot::Mutex;
use reqwest::Method;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64
}

fn rfc(ms: i64) -> String {
    nb_calendar::time::utc(ms).format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn graph_time(ms: i64) -> Value {
    json!({ "dateTime": nb_calendar::time::utc(ms).format("%Y-%m-%dT%H:%M:%S.0000000").to_string(), "timeZone": "UTC" })
}

// ------------------------------------------------------------------------------- simulateur

#[derive(Default)]
struct MockState {
    base: String,
    /// Début de la journée de demain (UTC) : ancre des événements.
    day0: i64,
    /// code → défi PKCE.
    codes: HashMap<String, String>,
    access: HashSet<String>,
    refresh_valid: HashSet<String>,
    refresh_used: Vec<String>,
    issued: u32,
    google_full_syncs: u32,
    google_incrementals: Vec<String>,
    google_gone_next: bool,
    google_v2: bool,
    watches: Vec<Value>,
    stops: Vec<Value>,
    revokes: Vec<String>,
    graph_requests: Vec<String>,
    subscriptions: Vec<Value>,
    sub_deletes: Vec<String>,
    validation_ok: Option<bool>,
    dowze_note_base: Option<String>,
    ics_body: String,
    ics_etag: String,
    ics_hits: u32,
    ics_not_modified: u32,
}

type Mock = Arc<Mutex<MockState>>;

fn bearer(h: &HeaderMap) -> String {
    h.get("authorization").and_then(|v| v.to_str().ok()).unwrap_or("").trim_start_matches("Bearer ").to_string()
}

fn unauthorized() -> Response {
    (StatusCode::UNAUTHORIZED, Json(json!({ "error": { "code": 401, "message": "Invalid Credentials" } }))).into_response()
}

async fn token(State(m): State<Mock>, Form(f): Form<HashMap<String, String>>, provider: &'static str) -> Response {
    let mut s = m.lock();
    let (cid, secret) = if provider == "google" { ("g-client", "g-secret") } else { ("m-client", "m-secret") };
    assert_eq!(f.get("client_id").map(String::as_str), Some(cid));
    assert_eq!(f.get("client_secret").map(String::as_str), Some(secret), "secret client transmis depuis la configuration");
    s.issued += 1;
    let access = format!("{provider}-access-{}", s.issued);
    s.access.insert(access.clone());
    match f["grant_type"].as_str() {
        "authorization_code" => {
            let challenge = s.codes.remove(&f["code"]).expect("code inconnu");
            assert_eq!(URL_SAFE_NO_PAD.encode(Sha256::digest(f["code_verifier"].as_bytes())), challenge, "PKCE");
            assert!(f["redirect_uri"].ends_with(&format!("/v1/calendar/connections/{provider}/callback")));
            let refresh = format!("{provider}-refresh-1");
            s.refresh_valid.insert(refresh.clone());
            let mut v = json!({ "access_token": access, "refresh_token": refresh, "expires_in": 3600, "token_type": "Bearer" });
            if provider == "google" {
                v["scope"] = json!("openid email https://www.googleapis.com/auth/calendar.readonly");
            } else {
                v["scope"] = json!("openid email offline_access User.Read Calendars.Read");
                let payload = URL_SAFE_NO_PAD.encode(json!({ "preferred_username": "Pro@Contoso.example" }).to_string());
                v["id_token"] = json!(format!("eyJhbGciOiJub25lIn0.{payload}.sig"));
            }
            Json(v).into_response()
        }
        "refresh_token" => {
            let r = f["refresh_token"].clone();
            s.refresh_used.push(r.clone());
            if !s.refresh_valid.contains(&r) {
                return (StatusCode::BAD_REQUEST, Json(json!({ "error": "invalid_grant" }))).into_response();
            }
            let mut v = json!({ "access_token": access, "expires_in": 3600, "token_type": "Bearer" });
            if provider == "microsoft" {
                // Rotation : chaque rafraîchissement émet un nouveau jeton long.
                s.refresh_valid.remove(&r);
                let next = format!("microsoft-refresh-{}", s.issued);
                s.refresh_valid.insert(next.clone());
                v["refresh_token"] = json!(next);
            }
            Json(v).into_response()
        }
        g => panic!("grant {g}"),
    }
}

fn google_master(day0: i64) -> Value {
    json!({
        "id": "m1", "status": "confirmed", "summary": "Point d'équipe",
        "start": { "dateTime": rfc(day0 + 9 * HOUR), "timeZone": "UTC" }, "end": { "dateTime": rfc(day0 + 9 * HOUR + 30 * 60_000), "timeZone": "UTC" },
        "recurrence": ["RRULE:FREQ=WEEKLY;COUNT=4"],
        "attendees": [{ "email": "moi@example.com", "self": true, "responseStatus": "accepted" }, { "email": "b@example.com" }, { "email": "c@example.com" }],
        "hangoutLink": "https://meet.google.com/abc-defg-hij"
    })
}

fn google_events(State(m): State<Mock>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let mut s = m.lock();
    if !s.access.contains(&bearer(&headers)) {
        return unauthorized();
    }
    assert_eq!(q.get("singleEvents").map(String::as_str), Some("false"), "séries développées par Dowze Note");
    let d0 = s.day0;
    let moved = json!({ "id": "m1_2", "recurringEventId": "m1", "status": "confirmed", "summary": "Point d'équipe (déplacé)",
        "originalStartTime": { "dateTime": rfc(d0 + 7 * DAY + 9 * HOUR), "timeZone": "UTC" },
        "start": { "dateTime": rfc(d0 + 7 * DAY + 15 * HOUR) }, "end": { "dateTime": rfc(d0 + 7 * DAY + 15 * HOUR + 30 * 60_000) } });
    let cancelled3 = json!({ "id": "m1_3", "recurringEventId": "m1", "status": "cancelled", "originalStartTime": { "dateTime": rfc(d0 + 14 * DAY + 9 * HOUR), "timeZone": "UTC" } });
    let review = json!({ "id": "r1", "status": "confirmed", "summary": "Revue de projet", "start": { "dateTime": rfc(d0 + 3 * DAY + 10 * HOUR) }, "end": { "dateTime": rfc(d0 + 3 * DAY + 11 * HOUR) } });
    if let Some(t) = q.get("syncToken") {
        s.google_incrementals.push(t.clone());
        assert!(!q.contains_key("timeMin"), "timeMin interdit avec syncToken");
        if s.google_gone_next {
            s.google_gone_next = false;
            return (StatusCode::GONE, Json(json!({ "error": { "code": 410, "message": "Sync token is no longer valid" } }))).into_response();
        }
        return match t.as_str() {
            "sync-1" => {
                s.google_v2 = true;
                Json(json!({ "items": [cancelled3, review, { "id": "s1", "status": "cancelled" }], "nextSyncToken": "sync-2" })).into_response()
            }
            _ => Json(json!({ "items": [], "nextSyncToken": t })).into_response(),
        };
    }
    assert!(q.contains_key("timeMin"));
    match q.get("pageToken").map(String::as_str) {
        None => {
            s.google_full_syncs += 1;
            Json(json!({ "items": [google_master(d0)], "nextPageToken": "p2" })).into_response()
        }
        Some("p2") if !s.google_v2 => {
            let single = json!({ "id": "s1", "status": "confirmed", "summary": "Partiel de chimie", "location": "Amphi B",
                "start": { "dateTime": rfc(d0 + 2 * DAY + 13 * HOUR) }, "end": { "dateTime": rfc(d0 + 2 * DAY + 15 * HOUR) } });
            Json(json!({ "items": [moved, single], "nextSyncToken": "sync-1" })).into_response()
        }
        Some("p2") => Json(json!({ "items": [moved, cancelled3, review], "nextSyncToken": "sync-3" })).into_response(),
        Some(p) => panic!("page {p}"),
    }
}

async fn graph_delta(State(m): State<Mock>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let mut s = m.lock();
    if !s.access.contains(&bearer(&headers)) {
        return unauthorized();
    }
    assert!(headers.get("prefer").and_then(|v| v.to_str().ok()).unwrap_or("").contains("outlook.timezone=\"UTC\""));
    let d0 = s.day0;
    let base = s.base.clone();
    let inst = |id: &str, start: i64| json!({ "id": id, "subject": "Comité", "type": "occurrence", "seriesMasterId": "SM1", "isAllDay": false,
        "start": graph_time(start), "end": graph_time(start + 30 * 60_000), "responseStatus": { "response": "accepted" }, "attendees": [{}, {}, {}, {}] });
    let interview = |subject: &str| json!({ "id": "B", "subject": subject, "type": "singleInstance", "isAllDay": false, "start": graph_time(d0 + DAY + 16 * HOUR), "end": graph_time(d0 + DAY + 17 * HOUR),
        "onlineMeeting": { "joinUrl": "https://teams.microsoft.com/l/meetup-join/xyz" }, "responseStatus": { "response": "tentativelyAccepted" } });
    if let Some(t) = q.get("$deltatoken") {
        s.graph_requests.push(format!("delta:{t}"));
        return match t.as_str() {
            "d1" => Json(json!({ "value": [{ "id": "A2", "@removed": { "reason": "deleted" } }, interview("Entretien (décalé)")], "@odata.deltaLink": format!("{base}/ms/graph/me/calendarView/delta?$deltatoken=d2") })).into_response(),
            _ => Json(json!({ "value": [], "@odata.deltaLink": format!("{base}/ms/graph/me/calendarView/delta?$deltatoken={t}") })).into_response(),
        };
    }
    if q.get("$skiptoken").map(String::as_str) == Some("p2") {
        s.graph_requests.push("page2".into());
        let holiday = json!({ "id": "C", "subject": "Férié", "isAllDay": true, "start": graph_time(d0 + 4 * DAY), "end": graph_time(d0 + 5 * DAY) });
        return Json(json!({ "value": [interview("Entretien"), holiday], "@odata.deltaLink": format!("{base}/ms/graph/me/calendarView/delta?$deltatoken=d1") })).into_response();
    }
    assert!(q.contains_key("startDateTime") && q.contains_key("endDateTime"));
    s.graph_requests.push("full".into());
    Json(json!({ "value": [inst("A1", d0 + 10 * HOUR), inst("A2", d0 + 7 * DAY + 10 * HOUR)], "@odata.nextLink": format!("{base}/ms/graph/me/calendarView/delta?$skiptoken=p2") })).into_response()
}

async fn graph_subscribe(State(m): State<Mock>, headers: HeaderMap, Json(b): Json<Value>) -> Response {
    let url = {
        let s = m.lock();
        if !s.access.contains(&bearer(&headers)) {
            return unauthorized();
        }
        b["notificationUrl"].as_str().unwrap().to_string()
    };
    assert_eq!(b["resource"], "me/events");
    // Graph valide l'URL de notification avant de créer l'abonnement.
    let r = reqwest::Client::new().post(format!("{url}?validationToken=valid%3Ation+42")).send().await.unwrap();
    let ok = r.status() == 200 && r.headers()["content-type"].to_str().unwrap().starts_with("text/plain") && r.text().await.unwrap() == "valid:tion 42";
    let mut s = m.lock();
    s.validation_ok = Some(ok);
    s.subscriptions.push(b.clone());
    (StatusCode::CREATED, Json(json!({ "id": format!("sub-{}", s.subscriptions.len()), "expirationDateTime": b["expirationDateTime"], "resource": "me/events" }))).into_response()
}

async fn mock_server() -> (String, Mock) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let m: Mock = Arc::new(Mutex::new(MockState { base: base.clone(), day0: (now_ms() / DAY + 1) * DAY, ..Default::default() }));
    let app = Router::new()
        .route("/google/token", post(|s: State<Mock>, f: Form<HashMap<String, String>>| token(s, f, "google")))
        .route("/ms/token", post(|s: State<Mock>, f: Form<HashMap<String, String>>| token(s, f, "microsoft")))
        .route("/google/revoke", post(|State(m): State<Mock>, Form(f): Form<HashMap<String, String>>| async move {
            m.lock().revokes.push(f["token"].clone());
            StatusCode::OK
        }))
        .route("/google/api/users/me/calendarList/primary", get(|State(m): State<Mock>, h: HeaderMap| async move {
            if !m.lock().access.contains(&bearer(&h)) {
                return unauthorized();
            }
            Json(json!({ "id": "Moi@Example.com", "primary": true })).into_response()
        }))
        .route("/google/api/calendars/primary/events", get(|s: State<Mock>, h: HeaderMap, q: Query<HashMap<String, String>>| async move { google_events(s, h, q) }))
        .route("/google/api/calendars/primary/events/watch", post(|State(m): State<Mock>, h: HeaderMap, Json(b): Json<Value>| async move {
            let mut s = m.lock();
            if !s.access.contains(&bearer(&h)) {
                return unauthorized();
            }
            assert_eq!(b["type"], "web_hook");
            s.watches.push(b.clone());
            let exp = (now_ms() + 7 * DAY).to_string();
            Json(json!({ "kind": "api#channel", "id": b["id"], "resourceId": format!("res-{}", s.watches.len()), "expiration": exp })).into_response()
        }))
        .route("/google/api/channels/stop", post(|State(m): State<Mock>, Json(b): Json<Value>| async move {
            m.lock().stops.push(b);
            StatusCode::NO_CONTENT
        }))
        .route("/ms/graph/me/calendarView/delta", get(graph_delta))
        .route("/ms/graph/subscriptions", post(graph_subscribe))
        .route("/ms/graph/subscriptions/{id}", delete(|State(m): State<Mock>, axum::extract::Path(id): axum::extract::Path<String>| async move {
            m.lock().sub_deletes.push(id);
            StatusCode::NO_CONTENT
        }))
        .route("/ics/feed.ics", get(|State(m): State<Mock>, h: HeaderMap| async move {
            let mut s = m.lock();
            s.ics_hits += 1;
            if h.get("if-none-match").and_then(|v| v.to_str().ok()) == Some(s.ics_etag.as_str()) {
                s.ics_not_modified += 1;
                return StatusCode::NOT_MODIFIED.into_response();
            }
            ([("content-type", "text/calendar"), ("etag", s.ics_etag.as_str())], s.ics_body.clone()).into_response()
        }))
        .route("/ics/redirect", get(|| async { (StatusCode::FOUND, [("location", "/ics/feed.ics")]) }))
        .route("/ics/page", get(|| async { ([("content-type", "text/html")], "<!doctype html><html><body>Réglages du calendrier</body></html>") }))
        .with_state(m.clone());
    tokio::spawn(async move {
        axum::serve(l, app).await.unwrap();
    });
    (base, m)
}

async fn server_with(base: &str, m: &Mock, ai: Option<Arc<MockProvider>>) -> TestServer {
    let base = base.to_string();
    let m2 = m.clone();
    start_with(Options {
        configure: Some(Box::new(move |cfg, p| {
            let s = &mut p.calsync;
            s.google = Some(OAuthClient {
                client_id: "g-client".into(),
                client_secret: Some("g-secret".into()),
                auth_url: format!("{base}/google/authorize"),
                token_url: format!("{base}/google/token"),
                revoke_url: Some(format!("{base}/google/revoke")),
                scopes: "openid email https://www.googleapis.com/auth/calendar.readonly".into(),
            });
            s.microsoft = Some(OAuthClient {
                client_id: "m-client".into(),
                client_secret: Some("m-secret".into()),
                auth_url: format!("{base}/ms/authorize"),
                token_url: format!("{base}/ms/token"),
                revoke_url: None,
                scopes: "openid email offline_access User.Read Calendars.Read".into(),
            });
            s.google_api_base = format!("{base}/google/api");
            s.graph_api_base = format!("{base}/ms/graph");
            s.webhook_base = Some(cfg.public_url.clone());
            s.ics_allow_http = true;
            s.ics_allow_private = true;
            s.background_tick_ms = 0;
            m2.lock().dowze_note_base = Some(cfg.public_url.clone());
            if let Some(ai) = ai {
                p.ai = ai;
            }
        })),
        ..Default::default()
    })
    .await
}

/// Parcours OAuth : `start` → URL d'autorisation → retour avec un code (PKCE vérifié par le
/// simulateur) → redirection vers l'application. Renvoie l'identifiant de connexion.
async fn connect(srv: &TestServer, u: &TestUser, m: &Mock, provider: &str) -> String {
    let r = u.post(&format!("/v1/calendar/connections/{provider}/start"), json!({ "return_to": "dowze-note://calendar-connected?from=test" })).await;
    let auth = url::Url::parse(r["authorize_url"].as_str().unwrap()).unwrap();
    let q: HashMap<String, String> = auth.query_pairs().into_owned().collect();
    assert_eq!(q["code_challenge_method"], "S256");
    assert_eq!(q["response_type"], "code");
    if provider == "google" {
        assert_eq!(q["access_type"], "offline");
        assert!(q["scope"].contains("calendar.readonly"));
    } else {
        assert!(q["scope"].contains("offline_access") && q["scope"].contains("Calendars.Read"));
    }
    let code = format!("code-{provider}");
    m.lock().codes.insert(code.clone(), q["code_challenge"].clone());
    let r = srv.http.get(format!("{}?code={code}&state={}", q["redirect_uri"], q["state"])).send().await.unwrap();
    assert_eq!(r.status(), 303, "{}", r.text().await.unwrap_or_default());
    assert_eq!(r.headers()["location"], "dowze-note://calendar-connected?from=test");
    // L'état n'est utilisable qu'une fois.
    let again = srv.http.get(format!("{}?code={code}&state={}", q["redirect_uri"], q["state"])).send().await.unwrap();
    assert_eq!(again.status(), 400);
    let conns = u.get("/v1/calendar/connections").await;
    conns["items"].as_array().unwrap().iter().find(|c| c["provider"] == provider).unwrap()["connection_id"].as_str().unwrap().to_string()
}

async fn wait_connection(u: &TestUser, id: &str, pred: impl Fn(&Value) -> bool) -> Value {
    for _ in 0..200 {
        let c = u.get("/v1/calendar/connections").await;
        if let Some(c) = c["items"].as_array().unwrap().iter().find(|c| c["connection_id"] == id) {
            if pred(c) {
                return c.clone();
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("connexion {id} jamais dans l'état attendu : {}", u.get("/v1/calendar/connections").await);
}

async fn events(u: &TestUser, from: i64, to: i64) -> Vec<Value> {
    u.get(&format!("/v1/calendar/events?from_ms={from}&to_ms={to}")).await["items"].as_array().unwrap().clone()
}

fn titles(ev: &[Value]) -> Vec<String> {
    ev.iter().map(|e| e["title"].as_str().unwrap().to_string()).collect()
}

// ------------------------------------------------------------------------------- Google

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn google_oauth_incremental_sync_push_and_disconnect() {
    let (base, m) = mock_server().await;
    let srv = server_with(&base, &m, None).await;
    let u = srv.user("moi@example.com").await;
    let id = connect(&srv, &u, &m, "google").await;
    let c = wait_connection(&u, &id, |c| c["last_sync_at_ms"].is_i64() && c["push_active"] == true).await;
    assert_eq!(c["account_email"], "moi@example.com", "adresse lue par calendarList/primary");
    assert_eq!(c["health"], "healthy");
    {
        let s = m.lock();
        assert_eq!(s.google_full_syncs, 1);
        assert_eq!(s.watches.len(), 1);
        assert!(s.watches[0]["address"].as_str().unwrap().ends_with("/v1/calendar/webhooks/google"));
    }
    let d0 = m.lock().day0;
    let from = d0 - DAY;
    let to = d0 + 30 * DAY;

    // Série développée par nb-calendar : 4 occurrences dont une déplacée ; examen ponctuel.
    let ev = events(&u, from, to).await;
    assert_eq!(titles(&ev), ["Point d'équipe", "Partiel de chimie", "Point d'équipe (déplacé)", "Point d'équipe", "Point d'équipe"]);
    let first = &ev[0];
    assert_eq!(first["start_ms"], d0 + 9 * HOUR);
    assert_eq!(first["join_url"], "https://meet.google.com/abc-defg-hij");
    assert_eq!(first["attendees_count"], 3);
    assert_eq!(first["kind"], "meeting");
    assert!(first["series_key"].as_str().unwrap().starts_with("google:"));
    assert_eq!(ev[1]["kind"], "exam");
    assert_eq!(ev[2]["start_ms"], d0 + 7 * DAY + 15 * HOUR);

    // Journal complet pour un nouveau client : la série porte son exception.
    let ch = u.get("/v1/calendar/changes?since=0").await;
    assert_eq!(ch["full"], true);
    let seq0 = ch["seq"].as_i64().unwrap();
    let master = ch["upserts"].as_array().unwrap().iter().find(|x| x["event"]["uid"] == "m1").unwrap();
    assert_eq!(master["event"]["overrides"].as_array().unwrap().len(), 1);
    assert_eq!(master["event"]["rrule"], "FREQ=WEEKLY;COUNT=4");

    // Webhook : jeton du canal vérifié.
    let (channel, token) = {
        let s = m.lock();
        (s.watches[0]["id"].as_str().unwrap().to_string(), s.watches[0]["token"].as_str().unwrap().to_string())
    };
    let hook = |ch: &str, tok: &str, state: &str| {
        srv.http.post(srv.url("/v1/calendar/webhooks/google")).header("x-goog-channel-id", ch).header("x-goog-channel-token", tok).header("x-goog-resource-state", state).send()
    };
    assert_eq!(hook(&channel, "mauvais", "exists").await.unwrap().status(), 403);
    assert_eq!(hook("inconnu", &token, "exists").await.unwrap().status(), 404);
    assert_eq!(hook(&channel, &token, "sync").await.unwrap().status(), 200);
    assert!(m.lock().google_incrementals.is_empty(), "« sync » n'annonce aucun changement");
    assert_eq!(hook(&channel, &token, "exists").await.unwrap().status(), 200);
    // Synchronisation incrémentale (syncToken) : occurrence annulée, événement ajouté, examen supprimé.
    let mut ch = Value::Null;
    for _ in 0..200 {
        ch = u.get(&format!("/v1/calendar/changes?since={seq0}")).await;
        if ch["seq"].as_i64().unwrap() > seq0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(m.lock().google_incrementals, ["sync-1"]);
    assert_eq!(ch["full"], false);
    // Les clés des exceptions (orphelines possibles) sont aussi retirées : la série les porte.
    let removed: Vec<&str> = ch["removals"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert!(removed.contains(&format!("google:{id}:s1").as_str()), "{removed:?}");
    assert!(!removed.iter().any(|k| k.ends_with(":m1") || k.ends_with(":r1")), "{removed:?}");
    let keys: Vec<&str> = ch["upserts"].as_array().unwrap().iter().map(|v| v["key"].as_str().unwrap()).collect();
    assert!(keys.contains(&format!("google:{id}:m1").as_str()) && keys.contains(&format!("google:{id}:r1").as_str()), "{keys:?}");
    let ev = events(&u, from, to).await;
    assert_eq!(titles(&ev), ["Point d'équipe", "Revue de projet", "Point d'équipe (déplacé)", "Point d'équipe"]);

    // Jeton d'accès expiré côté fournisseur : 401 → rafraîchissement → nouvel essai.
    m.lock().access.clear();
    let r = u.post("/v1/calendar/sync", json!({})).await;
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(m.lock().refresh_used, ["google-refresh-1"]);

    // Jeton de synchronisation expiré (410) : synchronisation complète, état identique.
    m.lock().google_gone_next = true;
    let r = u.post("/v1/calendar/sync", json!({})).await;
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(m.lock().google_full_syncs, 2);
    assert_eq!(titles(&events(&u, from, to).await), ["Point d'équipe", "Revue de projet", "Point d'équipe (déplacé)", "Point d'équipe"]);

    // Lecture périmée (> 5 min) : synchronisation avant la réponse.
    let before = m.lock().google_incrementals.len();
    srv.clock.advance(6 * 60_000);
    events(&u, from, to).await;
    assert_eq!(m.lock().google_incrementals.len(), before + 1);

    // Déconnexion : canal arrêté, jeton révoqué, événements retirés, journal à jour.
    let seq1 = u.get("/v1/calendar/changes?since=0").await["seq"].as_i64().unwrap();
    let (s, _) = u.status(Method::DELETE, &format!("/v1/calendar/connections/{id}"), None).await;
    assert_eq!(s, 204);
    {
        let st = m.lock();
        assert_eq!(st.stops.len(), 1);
        assert_eq!(st.stops[0]["resourceId"], "res-1");
        assert_eq!(st.revokes, ["google-refresh-1"]);
    }
    assert!(events(&u, from, to).await.is_empty());
    let ch = u.get(&format!("/v1/calendar/changes?since={seq1}")).await;
    assert!(ch["upserts"].as_array().unwrap().is_empty());
    assert_eq!(ch["removals"].as_array().unwrap().len(), 2);
    assert_eq!(hook(&channel, &token, "exists").await.unwrap().status(), 404);
    srv.stop().await;
}

// ------------------------------------------------------------------------------- Microsoft

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn microsoft_delta_subscription_rotation_and_revocation() {
    let (base, m) = mock_server().await;
    let srv = server_with(&base, &m, None).await;
    let u = srv.user("pro@contoso.example").await;
    let id = connect(&srv, &u, &m, "microsoft").await;
    let c = wait_connection(&u, &id, |c| c["last_sync_at_ms"].is_i64() && c["push_active"] == true).await;
    assert_eq!(c["account_email"], "pro@contoso.example", "adresse lue dans l'id_token");
    {
        let s = m.lock();
        assert_eq!(s.graph_requests, ["full", "page2"]);
        assert_eq!(s.validation_ok, Some(true), "écho du validationToken en text/plain");
        assert_eq!(s.subscriptions[0]["changeType"], "created,updated,deleted");
    }
    let d0 = m.lock().day0;
    let (from, to) = (d0 - DAY, d0 + 30 * DAY);
    let ev = events(&u, from, to).await;
    assert_eq!(titles(&ev), ["Comité", "Entretien", "Férié", "Comité"]);
    assert_eq!(ev[0]["series_key"], "microsoft:SM1");
    assert_eq!(ev[1]["join_url"], "https://teams.microsoft.com/l/meetup-join/xyz");
    assert_eq!(ev[1]["my_response"], "tentative");
    assert_eq!(ev[2]["all_day"], true);

    // Notification Graph : clientState vérifié, puis deltaLink.
    let (sub, cs) = {
        let s = m.lock();
        ("sub-1".to_string(), s.subscriptions[0]["clientState"].as_str().unwrap().to_string())
    };
    let r = srv.http.post(srv.url("/v1/calendar/webhooks/microsoft")).json(&json!({ "value": [{ "subscriptionId": sub, "clientState": "faux", "changeType": "updated" }] })).send().await.unwrap();
    assert_eq!(r.status(), 202);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(m.lock().graph_requests.len(), 2, "clientState invalide ignoré");
    let r = srv.http.post(srv.url("/v1/calendar/webhooks/microsoft")).json(&json!({ "value": [{ "subscriptionId": sub, "clientState": cs, "changeType": "updated" }] })).send().await.unwrap();
    assert_eq!(r.status(), 202);
    for _ in 0..200 {
        if titles(&events(&u, from, to).await).contains(&"Entretien (décalé)".to_string()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(m.lock().graph_requests[2], "delta:d1");
    assert_eq!(titles(&events(&u, from, to).await), ["Comité", "Entretien (décalé)", "Férié"]);

    // Rotation du jeton long : chaque rafraîchissement utilise le dernier émis.
    let expire = || sqlx::query("update calendar_connections set access_expires_at_ms = 0 where connection_id = $1::uuid").bind(&id).execute(&srv.st.db);
    expire().await.unwrap();
    assert_eq!(u.post("/v1/calendar/sync", json!({})).await["ok"], true);
    expire().await.unwrap();
    assert_eq!(u.post("/v1/calendar/sync", json!({})).await["ok"], true);
    {
        let s = m.lock();
        assert_eq!(s.refresh_used.len(), 2);
        assert_eq!(s.refresh_used[0], "microsoft-refresh-1");
        assert_ne!(s.refresh_used[1], "microsoft-refresh-1", "jeton tourné");
    }

    // Abonnement renouvelé par la boucle de fond (expiration < 1 jour).
    sqlx::query("update calendar_connections set push_expires_at_ms = $2 where connection_id = $1::uuid").bind(&id).bind(srv.st.clock.now_ms() + HOUR).execute(&srv.st.db).await.unwrap();
    dowze_note_server::calsync::background_pass(&srv.st).await.unwrap();
    let exp: i64 = sqlx::query_scalar("select push_expires_at_ms from calendar_connections where connection_id = $1::uuid").bind(&id).fetch_one(&srv.st.db).await.unwrap();
    assert!(exp > srv.st.clock.now_ms() + 2 * DAY);

    // Accès révoqué chez Microsoft : invalid_grant → « Reconnecter ».
    m.lock().refresh_valid.clear();
    expire().await.unwrap();
    let r = u.post("/v1/calendar/sync", json!({})).await;
    assert_eq!(r["ok"], false);
    let c = wait_connection(&u, &id, |c| c["health"] == "revoked").await;
    assert_eq!(c["health"], "revoked");
    // Les derniers événements connus restent affichés.
    assert_eq!(events(&u, from, to).await.len(), 3);
    let (s, _) = u.status(Method::DELETE, &format!("/v1/calendar/connections/{id}"), None).await;
    assert_eq!(s, 204);
    assert!(events(&u, from, to).await.is_empty());
    srv.stop().await;
}

// ------------------------------------------------------------------------------- ICS

fn ics(extra: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-CALNAME:Canvas L2\r\nBEGIN:VEVENT\r\nUID:td-1\r\nSUMMARY:TD de chimie\r\nDTSTART;TZID=Europe/Paris:20261116T100000\r\nDTEND;TZID=Europe/Paris:20261116T120000\r\n\
RRULE:FREQ=WEEKLY;COUNT=3\r\nEND:VEVENT\r\n{extra}END:VCALENDAR\r\n"
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ics_subscription_polling_and_validation() {
    let (base, m) = mock_server().await;
    {
        let mut s = m.lock();
        s.ics_body = ics("");
        s.ics_etag = "\"v1\"".into();
    }
    let srv = server_with(&base, &m, None).await;
    let u = srv.user("etu@example.com").await;
    let (s, v) = u.status(Method::POST, "/v1/calendar/ics-subscriptions", Some(json!({ "url": "pas une url" }))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (400, Some("invalid_url")));
    let (s, v) = u.status(Method::POST, "/v1/calendar/ics-subscriptions", Some(json!({ "url": format!("{base}/ics/page") }))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (422, Some("not_a_calendar")));
    // Redirection suivie.
    let sub = u.post("/v1/calendar/ics-subscriptions", json!({ "url": format!("{base}/ics/redirect") })).await;
    assert_eq!(sub["event_count"], 1);
    assert_eq!(sub["name"], "Canvas L2");
    assert_eq!(sub["host"], "127.0.0.1");
    let sid = sub["subscription_id"].as_str().unwrap().to_string();
    // L'URL est stockée chiffrée.
    let enc: Vec<u8> = sqlx::query_scalar("select url_enc from calendar_ics_subscriptions where subscription_id = $1::uuid").bind(&sid).fetch_one(&srv.st.db).await.unwrap();
    assert!(!String::from_utf8_lossy(&enc).contains("/ics/"));
    let from = nb_calendar::time::parse_ymd("2026-11-01").unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis();
    let to = from + 60 * DAY;
    let ev = events(&u, from, to).await;
    assert_eq!(ev.len(), 3);
    // 10:00 à Paris = 09:00 UTC.
    assert_eq!(nb_calendar::time::utc(ev[0]["start_ms"].as_i64().unwrap()).format("%Y-%m-%d %H:%M").to_string(), "2026-11-16 09:00");
    assert_eq!(ev[0]["kind"], "course");

    // Scrutation avec ETag : 304, rien ne change.
    let due = || sqlx::query("update calendar_ics_subscriptions set next_fetch_at_ms = 0").execute(&srv.st.db);
    due().await.unwrap();
    dowze_note_server::calsync::background_pass(&srv.st).await.unwrap();
    assert_eq!(m.lock().ics_not_modified, 1);
    // Flux modifié : nouvel examen.
    {
        let mut s = m.lock();
        s.ics_body = ics("BEGIN:VEVENT\r\nUID:exam-1\r\nSUMMARY:Examen final\r\nDTSTART;VALUE=DATE:20261215\r\nEND:VEVENT\r\n");
        s.ics_etag = "\"v2\"".into();
    }
    due().await.unwrap();
    dowze_note_server::calsync::background_pass(&srv.st).await.unwrap();
    let ev = events(&u, from, to).await;
    assert_eq!(titles(&ev).last().unwrap(), "Examen final");
    assert_eq!(ev.last().unwrap()["all_day"], true);
    assert_eq!(u.get("/v1/calendar/ics-subscriptions").await["items"][0]["event_count"], 2);
    let (s, _) = u.status(Method::DELETE, &format!("/v1/calendar/ics-subscriptions/{sid}"), None).await;
    assert_eq!(s, 204);
    assert!(events(&u, from, to).await.is_empty());
    srv.stop().await;

    // Configuration par défaut : http et adresses privées refusés (SSRF).
    let srv = start().await;
    let u = srv.user("ssrf@example.com").await;
    for url in ["https://127.0.0.1:9/cal.ics", "https://10.0.0.1/cal.ics", "https://[::1]/cal.ics", "https://localhost.localdomain.invalid/cal.ics"] {
        let (s, v) = u.status(Method::POST, "/v1/calendar/ics-subscriptions", Some(json!({ "url": url }))).await;
        assert!(s == 400 || s == 502, "{url} → {s} {v}");
        assert_ne!(v["error"]["code"], "not_a_calendar");
    }
    let (s, v) = u.status(Method::POST, "/v1/calendar/ics-subscriptions", Some(json!({ "url": "https://127.0.0.1:9/cal.ics" }))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (400, Some("invalid_url")));
    srv.stop().await;
}

// ------------------------------------------------------------------------------- syllabus

fn syllabus_json(is_syllabus: bool) -> String {
    json!({
        "is_syllabus": is_syllabus,
        "course": { "name": "CHIM 101 — Chimie générale", "meeting_time_line": "Lun/Mer 10:00–11:15" },
        "classes": [{ "title": "Cours magistral", "weekdays": ["mo", "we"], "start_time": "10:00", "end_time": "11:15", "first_date": "2026-09-07", "last_date": "2026-12-16", "location": "Amphi A" },
                    { "title": "Invalide", "weekdays": [], "start_time": "10:00", "end_time": "11:00", "first_date": null, "last_date": null, "location": null }],
        "events": [{ "title": "Partiel", "type": "exam", "date": "2026-10-12", "time": "14:00", "duration_seconds": 7200, "series_id": null },
                   { "title": "Rendu", "type": "deadline", "date": "2026-12-03", "time": "25:99", "duration_seconds": null, "series_id": null },
                   { "title": "Date fausse", "type": "other", "date": "12 octobre", "time": null, "duration_seconds": null, "series_id": null }]
    })
    .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn syllabus_extraction_with_mock_ai() {
    let (base, m) = mock_server().await;
    let ai = Arc::new(MockProvider::default());
    let srv = server_with(&base, &m, Some(ai.clone())).await;
    let u = srv.user("etu@example.com").await;
    let std_pdf = |n: u8| base64::engine::general_purpose::STANDARD.encode([b"%PDF-1.7\n".as_slice(), &[n; 32]].concat());
    let body = |p: String| json!({ "pdf_base64": p, "filename": "chim101.pdf", "timezone": "Europe/Paris", "today": "2026-11-13", "attempt": 1 });

    ai.push([MockReply::Text(syllabus_json(true))]);
    let r = u.post("/v1/calendar/syllabus/extract", body(std_pdf(1))).await;
    assert_eq!(r["course"]["name"], "CHIM 101 — Chimie générale");
    assert_eq!(r["classes"].as_array().unwrap().len(), 1, "séance sans jour retirée");
    assert_eq!(r["events"].as_array().unwrap().len(), 2, "date illisible retirée");
    assert_eq!(r["events"][1]["time"], Value::Null, "heure illisible effacée");
    assert!(r["extraction_id"].is_string());
    {
        let reqs = ai.requests.lock();
        let req = reqs.last().unwrap();
        assert_eq!(req.task, "syllabus_extract");
        assert!(req.json_schema.is_some());
        let content = &req.messages[0]["content"];
        assert_eq!(content[0]["type"], "document");
        assert_eq!(content[0]["source"]["media_type"], "application/pdf");
        assert!(req.system.contains("2026-11-13"));
    }
    // Le résultat est lu par le client nb-calendar.
    let parsed: nb_calendar::syllabus::ExtractResult = serde_json::from_value(r.clone()).unwrap();
    let review = nb_calendar::syllabus::Review::from_result(&parsed, nb_calendar::time::parse_ymd("2026-11-13").unwrap());
    assert_eq!(review.classes[0].schedule_label(), "lun, mer · 10:00–11:15");

    // Reprise du même document : résultat mémorisé, pas de nouvel appel.
    let n = ai.requests.lock().len();
    let again = u.post("/v1/calendar/syllabus/extract", body(std_pdf(1))).await;
    assert_eq!(again["reused"], true);
    assert_eq!(again["extraction_id"], r["extraction_id"]);
    assert_eq!(ai.requests.lock().len(), n);

    // Erreurs.
    let (s, v) = u.status(Method::POST, "/v1/calendar/syllabus/extract", Some(body(base64::engine::general_purpose::STANDARD.encode(b"PK\x03\x04docx")))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (422, Some("invalid_pdf")));
    ai.push([MockReply::Text(json!({ "is_syllabus": false, "course": { "name": "", "meeting_time_line": null }, "classes": [], "events": [] }).to_string())]);
    let (s, v) = u.status(Method::POST, "/v1/calendar/syllabus/extract", Some(body(std_pdf(2)))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (422, Some("not_a_syllabus")));
    ai.push([MockReply::Fail("surchargé".into())]);
    let (s, v) = u.status(Method::POST, "/v1/calendar/syllabus/extract", Some(body(std_pdf(3)))).await;
    assert_eq!((s, v["error"]["code"].as_str(), v["error"]["retryable"].as_bool()), (503, Some("server_busy"), Some(true)));
    let big = base64::engine::general_purpose::STANDARD.encode([b"%PDF".as_slice(), &vec![0u8; 14 * 1024 * 1024]].concat());
    let (s, v) = u.status(Method::POST, "/v1/calendar/syllabus/extract", Some(body(big))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (413, Some("pdf_too_large")));

    // Plafond horaire du plan gratuit (3) : les échecs n'ont rien consommé.
    for i in 4..6u8 {
        ai.push([MockReply::Text(syllabus_json(true))]);
        u.post("/v1/calendar/syllabus/extract", body(std_pdf(i))).await;
    }
    let (s, v) = u.status(Method::POST, "/v1/calendar/syllabus/extract", Some(body(std_pdf(9)))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (403, Some("quota_exceeded")));
    let failure = nb_calendar::syllabus::Failure::from_response(s, &serde_json::to_vec(&v).unwrap());
    assert!(matches!(failure, nb_calendar::syllabus::Failure::RateLimited { retry_at_ms: Some(_) }));

    // IA coupée par l'utilisateur.
    sqlx::query("update users set ai_enabled = false where user_id = $1").bind(u.user_id).execute(&srv.st.db).await.unwrap();
    let (s, v) = u.status(Method::POST, "/v1/calendar/syllabus/extract", Some(body(std_pdf(10)))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (403, Some("ai_disabled")));
    srv.stop().await;
}

/// Événements créés dans Dowze Note : création, modification et suppression préviennent les autres
/// appareils (`notify calendar_changed`), comme la synchronisation des fournisseurs.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn manual_event_changes_notify_other_devices() {
    let srv = common::start().await;
    let u = srv.user("manuel@example.com").await;
    let mut ws = u.ws().await;
    let changed = |m: &nb_proto::Message| matches!(m, nb_proto::Message::Notify { json } if json.contains("calendar_changed"));
    let start = 1_800_000_000_000i64;
    let id = u.post("/v1/calendar/manual-events", serde_json::json!({ "title": "Révision", "start_ms": start, "end_ms": start + 3_600_000 })).await["event_id"].as_str().unwrap().to_string();
    ws.wait_for(changed).await;
    assert!(events(&u, start - 1, start + 7_200_000).await.iter().any(|e| e["title"] == "Révision"), "cache vidé : l'événement est relu");
    let (s, _) = u.status(reqwest::Method::PATCH, &format!("/v1/calendar/manual-events/{id}"), Some(serde_json::json!({ "title": "Révision de chimie" }))).await;
    assert_eq!(s, 204);
    ws.wait_for(changed).await;
    assert!(events(&u, start - 1, start + 7_200_000).await.iter().any(|e| e["title"] == "Révision de chimie"));
    let (s, _) = u.status(reqwest::Method::DELETE, &format!("/v1/calendar/manual-events/{id}"), None).await;
    assert_eq!(s, 204);
    ws.wait_for(changed).await;
    assert!(events(&u, start - 1, start + 7_200_000).await.is_empty());
    // Suppression d'un événement inconnu : rien à annoncer.
    let (s, _) = u.status(reqwest::Method::DELETE, &format!("/v1/calendar/manual-events/{}", uuid::Uuid::now_v7()), None).await;
    assert_eq!(s, 204);
    assert!(ws.recv_timeout(std::time::Duration::from_millis(500)).await.is_none_or(|e| !changed(&e.body)));
    srv.stop().await;
}

/// Récurrence développée dans le fuseau propre de l'événement : réunion hebdomadaire à 09:00 à
/// Zurich pour un compte réglé sur New York. Le 25 octobre 2026, l'Europe passe à l'heure
/// d'hiver (les États-Unis le 1er novembre) : l'occurrence reste à 09:00 à Zurich (07:00Z puis
/// 08:00Z). Sans `tzid`, repli sur le fuseau du compte (heure de New York conservée).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn manual_recurrence_expands_in_the_event_time_zone() {
    let srv = common::start().await;
    let u = srv.user("zurich@example.com").await;
    let (s, _) = u.status(reqwest::Method::PATCH, "/v1/me", Some(serde_json::json!({ "timezone": "America/New_York" }))).await;
    assert_eq!(s, 200);
    let first = 1_792_393_200_000i64; // 2026-10-19T07:00Z = 09:00 à Zurich (UTC+2)
    let (from, to) = (1_792_281_600_000i64, 1_793_746_800_000i64);
    let starts = |items: &[Value], title: &str| -> Vec<i64> { items.iter().filter(|e| e["title"] == title).map(|e| e["start_ms"].as_i64().unwrap()).collect() };
    u.post("/v1/calendar/manual-events", json!({ "title": "Point Zurich", "start_ms": first, "end_ms": first + 3_600_000, "recurrence": "rrule", "rrule": "FREQ=WEEKLY", "tzid": "Europe/Zurich" })).await;
    u.post("/v1/calendar/manual-events", json!({ "title": "Sans fuseau", "start_ms": first, "end_ms": first + 3_600_000, "recurrence": "weekly" })).await;
    let items = events(&u, from, to).await;
    assert_eq!(starts(&items, "Point Zurich"), vec![first, 1_793_001_600_000, 1_793_606_400_000], "09:00 à Zurich avant et après le 25 octobre");
    // Repli : 03:00 à New York conservé ; New York change d'heure le 1er novembre.
    assert_eq!(starts(&items, "Sans fuseau"), vec![first, first + 7 * 86_400_000, first + 14 * 86_400_000 + 3_600_000]);
    // Fuseau stocké, rendu par la liste ; nom inconnu refusé.
    let list = u.get("/v1/calendar/manual-events").await;
    assert!(list["items"].as_array().unwrap().iter().any(|e| e["tzid"] == "Europe/Zurich"));
    let (s, _) = u.status(reqwest::Method::POST, "/v1/calendar/manual-events", Some(json!({ "title": "x", "start_ms": first, "end_ms": first, "tzid": "Mars/Olympus" }))).await;
    assert_eq!(s, 400);
    srv.stop().await;
}

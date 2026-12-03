//! Client du serveur, sans E/S (api-serveur §16 et ajouts de la phase 5) : la crate construit les
//! requêtes ([`HttpRequest`]) et lit les réponses ; la coquille (ou `nb-app`) les exécute avec son
//! propre client HTTP (`fetch` en wasm, `reqwest`/`URLSession`… ailleurs), ce qui garde la crate
//! compilable partout.
//!
//! | Route | Rôle |
//! |---|---|
//! | `GET /v1/calendar/connections` | connexions Google / Microsoft, santé, dernière synchro |
//! | `POST /v1/calendar/connections/{provider}/start` | `{return_to}` → `{authorize_url}` |
//! | `DELETE /v1/calendar/connections/{id}` | déconnexion (canaux de notification arrêtés) |
//! | `GET /v1/calendar/events?from_ms=&to_ms=` | occurrences agrégées (cache 5 min) |
//! | `POST /v1/calendar/sync` | « Synchroniser le calendrier » (toutes les sources, tout de suite) |
//! | `GET /v1/calendar/changes?since=` | journal des événements bruts (séries + exceptions) depuis `since` |
//! | `GET/POST /v1/calendar/ics-subscriptions`, `DELETE …/{id}` | flux ICS interrogé par le serveur |
//! | `GET /v1/calendar/links`, `PUT/DELETE …/events/{key}`, `…/series/{key}` | notes et dossiers liés |
//! | `GET/POST /v1/calendar/manual-events`, `PATCH/DELETE …/{id}` | événements créés dans Dowze Note |
//! | `POST /v1/calendar/syllabus/extract` | import de syllabus par IA |
//!
//! Le serveur prévient aussi par WebSocket : `notify {"type": "calendar_changed", "seq"}`.

use serde::{Deserialize, Serialize};

use crate::model::{Event, Occurrence};
use crate::syllabus::{ExtractRequest, ExtractResult, Failure};

/// Requête à exécuter (chemin relatif à la base du serveur, requête comprise).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub body: Option<Vec<u8>>,
    #[serde(default)]
    pub content_type: Option<String>,
}

impl HttpRequest {
    fn get(path: String) -> Self {
        HttpRequest { method: "GET".into(), path, body: None, content_type: None }
    }
    fn delete(path: String) -> Self {
        HttpRequest { method: "DELETE".into(), path, body: None, content_type: None }
    }
    fn json(method: &str, path: String, body: &impl Serialize) -> Self {
        HttpRequest { method: method.into(), path, body: Some(serde_json::to_vec(body).unwrap_or_default()), content_type: Some("application/json".into()) }
    }
}

/// Encode un segment de chemin (RFC 3986, caractères non réservés conservés).
pub fn encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Connexion de calendrier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    pub connection_id: String,
    pub provider: String,
    #[serde(default)]
    pub account_email: String,
    /// `healthy`, `refresh_failing`, `revoked` (reconnecter), `no_access` (sans permission
    /// d'agenda), `primary_only` (seul l'agenda principal).
    #[serde(default)]
    pub health: String,
    #[serde(default)]
    pub scopes: String,
    #[serde(default)]
    pub created_at_ms: i64,
    #[serde(default)]
    pub last_sync_at_ms: Option<i64>,
    /// Notifications en direct actives (canal Google / abonnement Graph).
    #[serde(default)]
    pub push_active: bool,
}

/// Abonnement ICS côté serveur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IcsSubscription {
    pub subscription_id: String,
    pub host: String,
    #[serde(default)]
    pub health: String,
    #[serde(default)]
    pub last_fetched_at_ms: Option<i64>,
    #[serde(default)]
    pub event_count: u32,
    #[serde(default)]
    pub name: Option<String>,
}

/// Événement brut du journal de changements.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredEvent {
    /// `google:{connexion}:{id}`, `ics:{abonnement}:{uid}`…
    pub key: String,
    pub event: Event,
}

/// Réponse de `GET /v1/calendar/changes`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Changes {
    pub seq: i64,
    #[serde(default)]
    pub upserts: Vec<StoredEvent>,
    #[serde(default)]
    pub removals: Vec<String>,
    /// Vrai : `since` trop ancien, `upserts` est l'état complet (remplacer la copie locale).
    #[serde(default)]
    pub full: bool,
}

/// Lien note / dossier.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Links {
    #[serde(default)]
    pub notes: Vec<NoteLink>,
    #[serde(default)]
    pub folders: Vec<FolderLink>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteLink {
    pub event_key: String,
    pub note_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderLink {
    pub series_key: String,
    pub folder_id: String,
}

/// Erreur de l'API (api-serveur §1.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub retryable: bool,
}

impl ApiError {
    /// Depuis un statut et un corps.
    pub fn from_response(status: u16, body: &[u8]) -> ApiError {
        let v: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
        ApiError { status, code: v["error"]["code"].as_str().unwrap_or("unknown").to_string(), retryable: v["error"]["retryable"].as_bool().unwrap_or(status >= 500 || status == 429 || status == 0) }
    }
}

fn parse<T: for<'de> Deserialize<'de>>(status: u16, body: &[u8]) -> Result<T, ApiError> {
    if !(200..300).contains(&status) {
        return Err(ApiError::from_response(status, body));
    }
    serde_json::from_slice(body).map_err(|_| ApiError { status, code: "bad_response".into(), retryable: true })
}

#[derive(Deserialize)]
struct Items<T> {
    items: Vec<T>,
}

/// Constructeurs de requêtes et lecteurs de réponses.
pub mod req {
    use super::*;

    pub fn connections() -> HttpRequest {
        HttpRequest::get("/v1/calendar/connections".into())
    }
    pub fn start_connection(provider: &str, return_to: Option<&str>) -> HttpRequest {
        HttpRequest::json("POST", format!("/v1/calendar/connections/{}/start", encode_segment(provider)), &serde_json::json!({ "return_to": return_to }))
    }
    pub fn delete_connection(id: &str) -> HttpRequest {
        HttpRequest::delete(format!("/v1/calendar/connections/{}", encode_segment(id)))
    }
    pub fn events(from_ms: i64, to_ms: i64) -> HttpRequest {
        HttpRequest::get(format!("/v1/calendar/events?from_ms={from_ms}&to_ms={to_ms}"))
    }
    /// `POST /v1/calendar/manual-events` (événement créé dans Dowze Note).
    pub fn manual_create(body: &serde_json::Value) -> HttpRequest {
        HttpRequest::json("POST", "/v1/calendar/manual-events".into(), body)
    }
    /// `DELETE /v1/calendar/manual-events/{id}`.
    pub fn manual_delete(server_id: &str) -> HttpRequest {
        HttpRequest::delete(format!("/v1/calendar/manual-events/{}", encode_segment(server_id)))
    }
    /// Corps d'envoi d'un événement manuel : instants UTC, règle de récurrence complète et
    /// fuseau propre de l'événement (`tzid`, IANA), dans lequel le serveur et les autres
    /// appareils développent la récurrence.
    pub fn manual_body(e: &crate::Event, user: chrono_tz::Tz) -> serde_json::Value {
        let start = e.start.to_utc_ms(user);
        let end = e.end.as_ref().map(|x| x.to_utc_ms(user)).unwrap_or(start + e.duration_ms.unwrap_or(3_600_000)).max(start);
        serde_json::json!({
            "title": e.title, "start_ms": start, "end_ms": end,
            "all_day": matches!(e.start, crate::EventTime::Date { .. }),
            "recurrence": e.rrule.as_ref().map(|_| "rrule"),
            "rrule": e.rrule.as_ref().map(|r| r.to_string()),
            "tzid": event_tzid(e, user),
        })
    }

    /// Fuseau IANA d'un événement : celui de son début ; heure flottante ou journée entière :
    /// fuseau de l'utilisateur ; décalage fixe : aucun.
    pub fn event_tzid(e: &crate::Event, user: chrono_tz::Tz) -> Option<String> {
        use crate::time::Zone;
        match &e.start {
            crate::EventTime::DateTime { zone: Zone::Named(n), .. } => crate::time::resolve_tz(n).map(|t| t.name().to_string()),
            crate::EventTime::DateTime { zone: Zone::Utc, .. } => Some("UTC".into()),
            crate::EventTime::DateTime { zone: Zone::Fixed(_), .. } => None,
            crate::EventTime::DateTime { zone: Zone::Floating, .. } | crate::EventTime::Date { .. } => Some(user.name().to_string()),
        }
    }
    /// Identifiant rendu par `POST /v1/calendar/manual-events` (`{event_id}`).
    pub fn parse_created(status: u16, body: &[u8]) -> Option<String> {
        if !(200..300).contains(&status) {
            return None;
        }
        serde_json::from_slice::<serde_json::Value>(body).ok()?["event_id"].as_str().map(String::from)
    }
    pub fn sync_now() -> HttpRequest {
        HttpRequest::json("POST", "/v1/calendar/sync".into(), &serde_json::json!({}))
    }
    pub fn changes(since: i64) -> HttpRequest {
        HttpRequest::get(format!("/v1/calendar/changes?since={since}"))
    }
    pub fn ics_subscriptions() -> HttpRequest {
        HttpRequest::get("/v1/calendar/ics-subscriptions".into())
    }
    pub fn ics_subscribe(url: &str) -> HttpRequest {
        HttpRequest::json("POST", "/v1/calendar/ics-subscriptions".into(), &serde_json::json!({ "url": url }))
    }
    pub fn ics_unsubscribe(id: &str) -> HttpRequest {
        HttpRequest::delete(format!("/v1/calendar/ics-subscriptions/{}", encode_segment(id)))
    }
    pub fn links() -> HttpRequest {
        HttpRequest::get("/v1/calendar/links".into())
    }
    pub fn link_event(event_key: &str, note_id: &str) -> HttpRequest {
        HttpRequest::json("PUT", format!("/v1/calendar/links/events/{}", encode_segment(event_key)), &serde_json::json!({ "note_id": note_id }))
    }
    pub fn link_series(series_key: &str, folder_id: &str) -> HttpRequest {
        HttpRequest::json("PUT", format!("/v1/calendar/links/series/{}", encode_segment(series_key)), &serde_json::json!({ "folder_id": folder_id }))
    }
    pub fn syllabus_extract(r: &ExtractRequest) -> HttpRequest {
        HttpRequest::json("POST", crate::syllabus::EXTRACT_PATH.into(), r)
    }

    pub fn parse_connections(status: u16, body: &[u8]) -> Result<Vec<Connection>, ApiError> {
        parse::<Items<Connection>>(status, body).map(|i| i.items)
    }
    pub fn parse_authorize_url(status: u16, body: &[u8]) -> Result<Option<String>, ApiError> {
        parse::<serde_json::Value>(status, body).map(|v| v["authorize_url"].as_str().map(str::to_string))
    }
    pub fn parse_events(status: u16, body: &[u8]) -> Result<Vec<Occurrence>, ApiError> {
        parse::<Items<Occurrence>>(status, body).map(|i| i.items)
    }
    pub fn parse_changes(status: u16, body: &[u8]) -> Result<Changes, ApiError> {
        parse(status, body)
    }
    pub fn parse_ics_subscriptions(status: u16, body: &[u8]) -> Result<Vec<IcsSubscription>, ApiError> {
        parse::<Items<IcsSubscription>>(status, body).map(|i| i.items)
    }
    pub fn parse_ics_subscribe(status: u16, body: &[u8]) -> Result<IcsSubscription, ApiError> {
        parse(status, body)
    }
    pub fn parse_links(status: u16, body: &[u8]) -> Result<Links, ApiError> {
        parse(status, body)
    }
    pub fn parse_syllabus(status: u16, body: &[u8]) -> Result<ExtractResult, Failure> {
        if !(200..300).contains(&status) {
            return Err(Failure::from_response(status, body));
        }
        serde_json::from_slice(body).map_err(|_| Failure::Other { code: "bad_response".into() })
    }
}

#[cfg(test)]
mod tests {

    /// Réunion hebdomadaire à 09:00 à Zurich, compte à New York : chaque occurrence reste à
    /// 09:00 à Zurich de part et d'autre du passage à l'heure d'hiver européenne (25 octobre),
    /// avant celui des États-Unis (1er novembre) ; le corps envoyé porte le `tzid`.
    #[test]
    fn manual_recurrence_keeps_its_own_time_zone() {
        use crate::{Event, EventTime, RRule, SourceKind, Zone};
        let zurich = Zone::Named("Europe/Zurich".into());
        let ny = crate::time::resolve_tz("America/New_York").unwrap();
        let day = |d: u32, h: u32| chrono::NaiveDate::from_ymd_opt(2026, 10, d).unwrap().and_hms_opt(h, 0, 0).unwrap();
        let mut e = Event::new(SourceKind::Manual, "manual-z", "Point d'équipe", EventTime::DateTime { local: day(19, 9), zone: zurich.clone() }, Some(EventTime::DateTime { local: day(19, 10), zone: zurich }));
        e.rrule = Some(RRule::parse("FREQ=WEEKLY").unwrap());
        let from = 1_792_281_600_000; // 2026-10-18T00:00Z
        let to = 1_793_746_800_000; // 2026-11-03T23:00Z
        let starts: Vec<i64> = e.occurrences(from, to, ny, crate::Persona::Professional).iter().map(|o| o.start_ms).collect();
        // 07:00Z (heure d'été, UTC+2), puis 08:00Z (heure d'hiver, UTC+1).
        assert_eq!(starts, vec![1_792_393_200_000, 1_793_001_600_000, 1_793_606_400_000]);
        let body = req::manual_body(&e, ny);
        assert_eq!(body["tzid"], "Europe/Zurich");
        assert_eq!(body["start_ms"], 1_792_393_200_000i64);
        assert!(RRule::parse(body["rrule"].as_str().unwrap()).is_ok());
        // Heure flottante : fuseau de l'utilisateur.
        let mut f = e.clone();
        f.start = EventTime::DateTime { local: day(19, 9), zone: Zone::Floating };
        assert_eq!(req::event_tzid(&f, ny).as_deref(), Some("America/New_York"));
    }
    use super::*;

    #[test]
    fn requests_and_parsing() {
        let r = req::link_event("google:abc@123/x", "n1");
        assert_eq!(r.path, "/v1/calendar/links/events/google%3Aabc%40123%2Fx");
        assert_eq!(r.method, "PUT");
        let occ = req::parse_events(200, br#"{"items":[{"event_key":"fake:1","series_key":"fake:cours","title":"Cours","start_ms":1,"end_ms":2,"all_day":false,"attendees_count":1,"my_response":"accepted","location":null,"join_url":null}]}"#).unwrap();
        assert_eq!(occ[0].series_key.as_deref(), Some("fake:cours"));
        let e = req::parse_connections(401, br#"{"error":{"code":"unauthenticated","retryable":false}}"#).unwrap_err();
        assert_eq!((e.status, e.code.as_str(), e.retryable), (401, "unauthenticated", false));
    }
}

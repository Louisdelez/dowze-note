//! Conversion des ressources des fournisseurs en [`Event`] : Google Calendar API v3 (`events`
//! avec `singleEvents=false` : séries avec `recurrence`, exceptions avec `recurringEventId` et
//! `originalStartTime`, suppressions `status: cancelled`) et Microsoft Graph (`calendarView/delta` :
//! occurrences déjà développées, `seriesMasterId`, suppressions `@removed`).
//!
//! Utilisé par le serveur (synchronisation incrémentale) ; pur, donc testable sans réseau.

use chrono::{DateTime, NaiveDateTime};
use serde_json::Value;

use crate::model::{Event, EventTime, Override, Response, SourceKind};
use crate::rrule::RRule;
use crate::time::{resolve_tz, Zone};

/// Élément reçu d'un fournisseur (sérialisable : le serveur le stocke tel quel).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum ProviderItem {
    /// Série ou événement ponctuel.
    Event { event: Event },
    /// Exception d'une série (`item_id` : identifiant propre de l'exception).
    Exception { item_id: String, series_uid: String, ov: Override },
    /// Élément supprimé.
    Removed { item_id: String },
}

impl ProviderItem {
    /// Identifiant de l'élément chez le fournisseur.
    pub fn item_id(&self) -> &str {
        match self {
            ProviderItem::Event { event } => &event.uid,
            ProviderItem::Exception { item_id, .. } | ProviderItem::Removed { item_id } => item_id,
        }
    }
}

fn s(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|x| !x.is_empty()).map(str::to_string)
}

/// Heure Google (`{date}` ou `{dateTime, timeZone}`).
pub fn google_time(v: &Value) -> Option<EventTime> {
    if let Some(d) = v["date"].as_str() {
        return crate::time::parse_ymd(d).map(|date| EventTime::Date { date });
    }
    let dt = DateTime::parse_from_rfc3339(v["dateTime"].as_str()?).ok()?;
    match v["timeZone"].as_str().and_then(resolve_tz) {
        Some(tz) => Some(EventTime::DateTime { local: dt.with_timezone(&tz).naive_local(), zone: Zone::Named(tz.name().into()) }),
        None => Some(EventTime::utc(dt.timestamp_millis())),
    }
}

/// Lit une ligne `recurrence` Google (`RRULE:`, `EXDATE;TZID=…:…`, `RDATE…`).
fn google_recurrence(e: &mut Event, lines: &[Value]) {
    for l in lines.iter().filter_map(Value::as_str) {
        let Some(p) = crate::ics::parse_line(l) else { continue };
        match p.name.as_str() {
            "RRULE" => e.rrule = RRule::parse(&p.value).ok(),
            "EXDATE" | "RDATE" => {
                let date_only = p.params.iter().any(|(k, v)| k == "VALUE" && v.eq_ignore_ascii_case("DATE"));
                let tzid = p.params.iter().find(|(k, _)| k == "TZID").map(|(_, v)| v.as_str());
                for v in p.value.split(',') {
                    if let Some((dt, utc, is_date)) = crate::rrule::parse_ics_datetime(v) {
                        let t = if date_only || is_date {
                            EventTime::Date { date: dt.date() }
                        } else if utc {
                            EventTime::DateTime { local: dt, zone: Zone::Utc }
                        } else {
                            EventTime::DateTime { local: dt, zone: tzid.and_then(Zone::from_tzid).unwrap_or(Zone::Floating) }
                        };
                        if p.name == "EXDATE" {
                            e.exdates.push(t);
                        } else {
                            e.rdates.push(t);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn google_join(v: &Value) -> Option<String> {
    s(&v["hangoutLink"])
        .or_else(|| v["conferenceData"]["entryPoints"].as_array().and_then(|a| a.iter().find(|p| p["entryPointType"] == "video")).and_then(|p| s(&p["uri"])))
        .or_else(|| v["location"].as_str().and_then(crate::ics::find_join_url))
        .or_else(|| v["description"].as_str().and_then(crate::ics::find_join_url))
}

/// Événement Google → élément.
pub fn google_item(v: &Value) -> Option<ProviderItem> {
    let id = s(&v["id"])?;
    let cancelled = v["status"] == "cancelled";
    if let Some(master) = s(&v["recurringEventId"]) {
        let rid = google_time(&v["originalStartTime"])?;
        let ov = Override {
            recurrence_id: rid,
            cancelled,
            start: google_time(&v["start"]),
            end: google_time(&v["end"]),
            title: s(&v["summary"]),
            location: s(&v["location"]),
            join_url: google_join(v),
        };
        return Some(ProviderItem::Exception { item_id: id, series_uid: master, ov });
    }
    if cancelled {
        return Some(ProviderItem::Removed { item_id: id });
    }
    let start = google_time(&v["start"])?;
    let mut e = Event::new(SourceKind::Google, id, s(&v["summary"]).unwrap_or_default(), start, google_time(&v["end"]));
    e.description = s(&v["description"]);
    e.location = s(&v["location"]);
    e.join_url = google_join(v);
    if let Some(lines) = v["recurrence"].as_array() {
        google_recurrence(&mut e, lines);
    }
    let attendees = v["attendees"].as_array().cloned().unwrap_or_default();
    e.attendees_count = attendees.len() as u32;
    e.my_response = attendees.iter().find(|a| a["self"] == true).and_then(|a| a["responseStatus"].as_str()).map(Response::parse).unwrap_or(if v["organizer"]["self"] == true { Response::Accepted } else { Response::None });
    e.updated_ms = v["updated"].as_str().and_then(|u| DateTime::parse_from_rfc3339(u).ok()).map(|d| d.timestamp_millis());
    Some(ProviderItem::Event { event: e })
}

/// Heure Graph (`{dateTime: "2026-11-02T10:00:00.0000000", timeZone}`).
pub fn graph_time(v: &Value, all_day: bool) -> Option<EventTime> {
    let raw = v["dateTime"].as_str()?;
    let base = raw.split('.').next().unwrap_or(raw).trim_end_matches('Z');
    let local = NaiveDateTime::parse_from_str(base, "%Y-%m-%dT%H:%M:%S").ok()?;
    if all_day {
        return Some(EventTime::Date { date: local.date() });
    }
    let zone = match v["timeZone"].as_str() {
        None => Zone::Utc,
        Some(t) => Zone::from_tzid(t).unwrap_or(Zone::Utc),
    };
    Some(EventTime::DateTime { local, zone })
}

/// Occurrence ou événement Graph → élément.
pub fn graph_item(v: &Value) -> Option<ProviderItem> {
    let id = s(&v["id"])?;
    if v.get("@removed").is_some() || v["isCancelled"] == true {
        return Some(ProviderItem::Removed { item_id: id });
    }
    let all_day = v["isAllDay"].as_bool().unwrap_or(false);
    let start = graph_time(&v["start"], all_day)?;
    let mut e = Event::new(SourceKind::Microsoft, id, s(&v["subject"]).unwrap_or_default(), start, graph_time(&v["end"], all_day));
    e.description = s(&v["bodyPreview"]);
    e.location = s(&v["location"]["displayName"]);
    e.join_url = s(&v["onlineMeeting"]["joinUrl"]).or_else(|| s(&v["onlineMeetingUrl"])).or_else(|| e.location.as_deref().and_then(crate::ics::find_join_url)).or_else(|| e.description.as_deref().and_then(crate::ics::find_join_url));
    e.series_uid = s(&v["seriesMasterId"]);
    e.attendees_count = v["attendees"].as_array().map(|a| a.len() as u32).unwrap_or(0);
    e.my_response = v["responseStatus"]["response"].as_str().map(Response::parse).unwrap_or(Response::None);
    e.updated_ms = v["lastModifiedDateTime"].as_str().and_then(|u| DateTime::parse_from_rfc3339(u).ok()).map(|d| d.timestamp_millis());
    Some(ProviderItem::Event { event: e })
}

/// Assemble des éléments stockés : exceptions fusionnées dans leur série (une exception
/// orpheline, série hors de la fenêtre de synchronisation, devient un événement ponctuel).
pub fn assemble(items: Vec<ProviderItem>) -> Vec<Event> {
    let source = items.iter().find_map(|i| if let ProviderItem::Event { event } = i { Some(event.source) } else { None }).unwrap_or(SourceKind::Google);
    let mut events: Vec<Event> = Vec::new();
    let mut exceptions: Vec<(String, String, Override)> = Vec::new();
    for it in items {
        match it {
            ProviderItem::Event { event } => events.push(event),
            ProviderItem::Exception { item_id, series_uid, ov } => exceptions.push((item_id, series_uid, ov)),
            ProviderItem::Removed { .. } => {}
        }
    }
    for (item_id, series, ov) in exceptions {
        if let Some(m) = events.iter_mut().find(|e| e.uid == series) {
            m.overrides.retain(|o| o.recurrence_id != ov.recurrence_id);
            m.overrides.push(ov);
        } else if !ov.cancelled {
            if let Some(start) = ov.start.clone() {
                let mut e = Event::new(source, item_id, ov.title.clone().unwrap_or_default(), start, ov.end.clone());
                e.location = ov.location.clone();
                e.join_url = ov.join_url.clone();
                e.series_uid = Some(series);
                events.push(e);
            }
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Persona;
    use chrono_tz::Europe::Paris;
    use serde_json::json;

    #[test]
    fn google_series_with_exception_and_cancel() {
        let master = json!({
            "id": "m1", "status": "confirmed", "summary": "Point hebdo",
            "start": {"dateTime": "2026-11-02T10:00:00+01:00", "timeZone": "Europe/Paris"},
            "end": {"dateTime": "2026-11-02T10:30:00+01:00", "timeZone": "Europe/Paris"},
            "recurrence": ["RRULE:FREQ=WEEKLY;COUNT=4", "EXDATE;TZID=Europe/Paris:20261116T100000"],
            "attendees": [{"email": "a@x", "self": true, "responseStatus": "accepted"}, {"email": "b@x"}],
            "hangoutLink": "https://meet.google.com/abc-defg-hij"
        });
        let moved = json!({
            "id": "m1_20261109T090000Z", "recurringEventId": "m1", "status": "confirmed", "summary": "Point hebdo (déplacé)",
            "originalStartTime": {"dateTime": "2026-11-09T10:00:00+01:00", "timeZone": "Europe/Paris"},
            "start": {"dateTime": "2026-11-09T15:00:00+01:00"}, "end": {"dateTime": "2026-11-09T15:30:00+01:00"}
        });
        let cancelled = json!({ "id": "m1_20261123T090000Z", "recurringEventId": "m1", "status": "cancelled",
            "originalStartTime": {"dateTime": "2026-11-23T10:00:00+01:00", "timeZone": "Europe/Paris"} });
        let items: Vec<ProviderItem> = [master, moved, cancelled].iter().filter_map(google_item).collect();
        let events = assemble(items);
        assert_eq!(events.len(), 1);
        let occ = events[0].occurrences(0, i64::MAX / 2, Paris, Persona::Professional);
        let t: Vec<String> = occ.iter().map(|o| crate::time::utc(o.start_ms).with_timezone(&Paris).format("%d %H:%M").to_string()).collect();
        assert_eq!(t, ["02 10:00", "09 15:00"]);
        assert_eq!(occ[0].join_url.as_deref(), Some("https://meet.google.com/abc-defg-hij"));
        assert_eq!(occ[0].my_response, "accepted");
        assert_eq!(occ[0].attendees_count, 2);
        assert_eq!(google_item(&json!({"id": "gone", "status": "cancelled"})), Some(ProviderItem::Removed { item_id: "gone".into() }));
    }

    #[test]
    fn graph_instances() {
        let v = json!({
            "id": "AAMk1", "subject": "Revue", "isAllDay": false, "seriesMasterId": "SM1", "type": "occurrence",
            "start": {"dateTime": "2026-11-13T09:00:00.0000000", "timeZone": "UTC"},
            "end": {"dateTime": "2026-11-13T09:45:00.0000000", "timeZone": "UTC"},
            "onlineMeeting": {"joinUrl": "https://teams.microsoft.com/l/meetup-join/1"},
            "responseStatus": {"response": "tentativelyAccepted"}, "attendees": [{}, {}, {}]
        });
        let Some(ProviderItem::Event { event: e }) = graph_item(&v) else { panic!() };
        let o = &e.occurrences(0, i64::MAX / 2, Paris, Persona::Professional)[0];
        assert_eq!(o.series_key.as_deref(), Some("microsoft:SM1"));
        assert_eq!(o.event_key, "microsoft:AAMk1");
        assert_eq!(o.end_ms - o.start_ms, 45 * 60_000);
        assert_eq!(o.response(), Response::Tentative);
        assert_eq!(graph_item(&json!({"id": "x", "@removed": {"reason": "deleted"}})), Some(ProviderItem::Removed { item_id: "x".into() }));
        let ad = json!({"id": "d", "subject": "Férié", "isAllDay": true, "start": {"dateTime": "2026-11-11T00:00:00.0000000", "timeZone": "UTC"}, "end": {"dateTime": "2026-11-12T00:00:00.0000000", "timeZone": "UTC"}});
        let Some(ProviderItem::Event { event: e }) = graph_item(&ad) else { panic!() };
        assert!(e.start.is_date());
    }
}

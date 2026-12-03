//! Import ICS (RFC 5545), permissif : flux d'un LMS (Canvas, Blackboard, Moodle), exports Google,
//! Outlook / Exchange, Apple.
//!
//! * Lignes repliées (CRLF ou LF suivi d'un espace ou d'une tabulation), BOM, lignes vides et
//!   lignes malformées ignorées ; paramètres entre guillemets ; échappements `\n \, \; \\`.
//! * `VEVENT` : `UID`, `SUMMARY`, `DESCRIPTION`, `LOCATION`, `URL`, `DTSTART` / `DTEND` /
//!   `DURATION` (date, UTC, flottante ou `TZID`), `RRULE`, `RDATE`, `EXDATE`, `RECURRENCE-ID`
//!   (fusionnés dans la série), `STATUS`, `ATTENDEE` (compte, `PARTSTAT` de l'utilisateur si son
//!   adresse est connue), `CATEGORIES`, liens de visio (`X-GOOGLE-CONFERENCE`,
//!   `X-MICROSOFT-SKYPETEAMSMEETINGURL`, ou URL reconnue dans le lieu ou la description).
//! * `TZID` : IANA, Windows, préfixes Mozilla ; sinon décalage `TZOFFSETTO` du bloc `STANDARD` du
//!   `VTIMEZONE` correspondant ; sinon `X-WR-TIMEZONE` ; sinon heure flottante.
//!
//! Règles du dialogue « Ajouter l'URL d'un calendrier » (écran 49 §4.3) : [`normalize_url`],
//! [`FetchPolicy`], [`check_fetched`].

use std::collections::HashMap;

use chrono::Duration;
use serde::{Deserialize, Serialize};

use crate::model::{Event, EventTime, Override, Response, SourceKind};
use crate::rrule::{parse_ics_datetime, RRule};
use crate::time::Zone;

/// Calendrier lu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IcsCalendar {
    /// `X-WR-CALNAME`.
    pub name: Option<String>,
    /// `X-WR-TIMEZONE`.
    pub timezone: Option<String>,
    /// Séries et événements ponctuels (exceptions fusionnées).
    pub events: Vec<Event>,
    /// Lignes ou composants ignorés (diagnostic).
    pub skipped: usize,
}

/// Ligne de contenu.
#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub name: String,
    pub params: Vec<(String, String)>,
    pub value: String,
}

impl Prop {
    fn param(&self, k: &str) -> Option<&str> {
        self.params.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|(_, v)| v.as_str())
    }
}

/// Déplie les lignes repliées.
pub fn unfold(text: &str) -> Vec<String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut out: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(rest) = line.strip_prefix(' ').or_else(|| line.strip_prefix('\t')) {
            if let Some(last) = out.last_mut() {
                last.push_str(rest);
                continue;
            }
        }
        if !line.trim().is_empty() {
            out.push(line.to_string());
        }
    }
    out
}

/// Lit une ligne de contenu `NOM;P=V;P2="a:b":valeur`.
pub fn parse_line(line: &str) -> Option<Prop> {
    let mut in_quotes = false;
    let mut colon = None;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_quotes = !in_quotes,
            ':' if !in_quotes => {
                colon = Some(i);
                break;
            }
            _ => {}
        }
    }
    let colon = colon?;
    let (head, value) = (&line[..colon], &line[colon + 1..]);
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut q = false;
    for c in head.chars() {
        match c {
            '"' => q = !q,
            ';' if !q => parts.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    parts.push(cur);
    let name = parts.first()?.trim().to_ascii_uppercase();
    if name.is_empty() {
        return None;
    }
    let params = parts[1..].iter().filter_map(|p| p.split_once('=').map(|(k, v)| (k.trim().to_ascii_uppercase(), v.trim().to_string()))).collect();
    Some(Prop { name, params, value: value.to_string() })
}

/// Déséchappe une valeur TEXT.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Durée ISO 8601 / RFC 5545 (`PT1H30M`, `P1D`, `-PT15M`, `P2W`) en ms.
pub fn parse_duration_ms(s: &str) -> Option<i64> {
    let s = s.trim();
    let (sign, s) = match s.strip_prefix('-') {
        Some(r) => (-1, r),
        None => (1, s.strip_prefix('+').unwrap_or(s)),
    };
    let s = s.strip_prefix('P').or_else(|| s.strip_prefix('p'))?;
    let mut total: i64 = 0;
    let mut num = String::new();
    let mut in_time = false;
    for c in s.chars() {
        match c.to_ascii_uppercase() {
            'T' => in_time = true,
            d if d.is_ascii_digit() => num.push(d),
            unit => {
                let n: i64 = num.parse().ok()?;
                num.clear();
                total += n * match (unit, in_time) {
                    ('W', _) => 7 * 86_400_000,
                    ('D', _) => 86_400_000,
                    ('H', true) => 3_600_000,
                    ('M', true) => 60_000,
                    ('S', true) => 1000,
                    _ => return None,
                };
            }
        }
    }
    Some(sign * total)
}

/// Hôtes de visioconférence reconnus dans un lieu ou une description.
const MEETING_HOSTS: &[&str] = &["zoom.us/", "meet.google.com/", "teams.microsoft.com/", "teams.live.com/", "webex.com/", "whereby.com/", "gotomeeting.com/", "meet.jit.si/", "bluejeans.com/", "chime.aws/", "around.co/"];

/// Premier lien de visio trouvé dans un texte.
pub fn find_join_url(text: &str) -> Option<String> {
    for tok in text.split(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == '"' || c == '\'' || c == '(' || c == ')') {
        let t = tok.trim_end_matches(['.', ',', ';']);
        if (t.starts_with("https://") || t.starts_with("http://")) && MEETING_HOSTS.iter().any(|h| t.contains(h)) {
            return Some(t.to_string());
        }
    }
    None
}

struct VTimezone {
    tzid: String,
    location: Option<String>,
    standard_offset: Option<i32>,
}

fn parse_offset(s: &str) -> Option<i32> {
    let s = s.trim();
    let (sign, r) = match s.chars().next()? {
        '+' => (1, &s[1..]),
        '-' => (-1, &s[1..]),
        _ => (1, s),
    };
    if r.len() < 4 {
        return None;
    }
    let h: i32 = r[0..2].parse().ok()?;
    let m: i32 = r[2..4].parse().ok()?;
    let sec: i32 = if r.len() >= 6 { r[4..6].parse().ok()? } else { 0 };
    Some(sign * (h * 3600 + m * 60 + sec))
}

struct Ctx {
    zones: HashMap<String, Zone>,
    default_zone: Option<Zone>,
}

impl Ctx {
    fn zone_of(&self, tzid: Option<&str>) -> Zone {
        match tzid {
            Some(t) => Zone::from_tzid(t).or_else(|| self.zones.get(t.trim_matches('"')).cloned()).or_else(|| self.default_zone.clone()).unwrap_or(Zone::Floating),
            None => self.default_zone.clone().unwrap_or(Zone::Floating),
        }
    }

    fn time(&self, p: &Prop) -> Option<EventTime> {
        let date_only = p.param("VALUE").is_some_and(|v| v.eq_ignore_ascii_case("DATE"));
        let v = p.value.split(',').next().unwrap_or("");
        self.time_value(v, p.param("TZID"), date_only)
    }

    fn time_value(&self, v: &str, tzid: Option<&str>, date_only: bool) -> Option<EventTime> {
        let (dt, utc, is_date) = parse_ics_datetime(v)?;
        if date_only || is_date {
            return Some(EventTime::Date { date: dt.date() });
        }
        let zone = if utc { Zone::Utc } else { self.zone_of(tzid) };
        Some(EventTime::DateTime { local: dt, zone })
    }

    fn times(&self, p: &Prop) -> Vec<EventTime> {
        let date_only = p.param("VALUE").is_some_and(|v| v.eq_ignore_ascii_case("DATE"));
        if p.param("VALUE").is_some_and(|v| v.eq_ignore_ascii_case("PERIOD")) {
            return p.value.split(',').filter_map(|v| v.split('/').next()).filter_map(|v| self.time_value(v, p.param("TZID"), false)).collect();
        }
        p.value.split(',').filter_map(|v| self.time_value(v, p.param("TZID"), date_only)).collect()
    }
}

/// Lit un calendrier ICS. `me` : adresses de l'utilisateur (pour sa réponse `PARTSTAT`).
pub fn parse(text: &str, me: &[String]) -> IcsCalendar {
    let lines = unfold(text);
    let mut cal = IcsCalendar::default();
    // Première passe : fuseaux.
    let mut tzs: Vec<VTimezone> = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    for l in &lines {
        let Some(p) = parse_line(l) else { continue };
        match p.name.as_str() {
            "BEGIN" => {
                let c = p.value.trim().to_ascii_uppercase();
                if c == "VTIMEZONE" {
                    tzs.push(VTimezone { tzid: String::new(), location: None, standard_offset: None });
                }
                stack.push(c);
            }
            "END" => {
                stack.pop();
            }
            "TZID" if stack.last().map(String::as_str) == Some("VTIMEZONE") => {
                if let Some(t) = tzs.last_mut() {
                    t.tzid = p.value.trim().to_string();
                }
            }
            "X-LIC-LOCATION" if stack.last().map(String::as_str) == Some("VTIMEZONE") => {
                if let Some(t) = tzs.last_mut() {
                    t.location = Some(p.value.trim().to_string());
                }
            }
            "TZOFFSETTO" if stack.last().map(String::as_str) == Some("STANDARD") => {
                if let Some(t) = tzs.last_mut() {
                    t.standard_offset = parse_offset(&p.value);
                }
            }
            "X-WR-CALNAME" if stack.len() == 1 => cal.name = Some(unescape(&p.value)),
            "X-WR-TIMEZONE" if stack.len() == 1 => cal.timezone = Some(p.value.trim().to_string()),
            _ => {}
        }
    }
    let mut ctx = Ctx { zones: HashMap::new(), default_zone: cal.timezone.as_deref().and_then(Zone::from_tzid) };
    for t in tzs {
        let z = Zone::from_tzid(&t.tzid).or_else(|| t.location.as_deref().and_then(Zone::from_tzid)).or(t.standard_offset.map(Zone::Fixed));
        if let Some(z) = z {
            ctx.zones.insert(t.tzid, z);
        }
    }

    // Deuxième passe : événements.
    let me_lower: Vec<String> = me.iter().map(|m| m.to_lowercase()).collect();
    let mut masters: Vec<Event> = Vec::new();
    let mut exceptions: Vec<(String, Override, Event)> = Vec::new();
    let mut depth_in_event: Option<usize> = None;
    let mut props: Vec<Prop> = Vec::new();
    let mut depth = 0usize;
    for l in &lines {
        let Some(p) = parse_line(l) else {
            cal.skipped += 1;
            continue;
        };
        match p.name.as_str() {
            "BEGIN" => {
                depth += 1;
                if p.value.trim().eq_ignore_ascii_case("VEVENT") && depth_in_event.is_none() {
                    depth_in_event = Some(depth);
                    props.clear();
                }
            }
            "END" => {
                if depth_in_event == Some(depth) && p.value.trim().eq_ignore_ascii_case("VEVENT") {
                    depth_in_event = None;
                    match build_event(&ctx, &props, &me_lower) {
                        Some((e, Some(ov))) => exceptions.push((e.uid.clone(), ov, e)),
                        Some((e, None)) => masters.push(e),
                        None => cal.skipped += 1,
                    }
                }
                depth = depth.saturating_sub(1);
            }
            _ if depth_in_event.is_some() && depth_in_event == Some(depth) => props.push(p),
            _ => {}
        }
    }
    for (uid, ov, standalone) in exceptions {
        match masters.iter_mut().find(|m| m.uid == uid && m.is_recurring()) {
            Some(m) => {
                m.overrides.retain(|o| o.recurrence_id != ov.recurrence_id);
                m.overrides.push(ov);
            }
            None if !ov.cancelled => {
                // Exception orpheline : on la garde comme événement ponctuel.
                let mut e = standalone;
                e.uid = format!("{}@{}", e.uid, ov.recurrence_id.local().format("%Y%m%dT%H%M%S"));
                masters.push(e);
            }
            None => {}
        }
    }
    // UID dupliqués (flux mal formés) : la dernière version gagne.
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut out: Vec<Event> = Vec::new();
    for e in masters {
        match seen.get(&e.uid) {
            Some(i) => out[*i] = e,
            None => {
                seen.insert(e.uid.clone(), out.len());
                out.push(e);
            }
        }
    }
    cal.events = out;
    cal
}

fn build_event(ctx: &Ctx, props: &[Prop], me: &[String]) -> Option<(Event, Option<Override>)> {
    let get = |n: &str| props.iter().find(|p| p.name == n);
    let start = ctx.time(get("DTSTART")?)?;
    let uid = get("UID").map(|p| p.value.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| {
        // Sans UID : identifiant dérivé du début et du titre (stable entre deux lectures).
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in format!("{:?}{}", start, get("SUMMARY").map(|p| p.value.as_str()).unwrap_or("")).bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        format!("nouid-{h:016x}")
    });
    let title = get("SUMMARY").map(|p| unescape(&p.value).trim().to_string()).unwrap_or_default();
    let mut e = Event::new(SourceKind::Ics, uid, title, start.clone(), None);
    e.end = get("DTEND").and_then(|p| ctx.time(p)).or_else(|| get("DUE").and_then(|p| ctx.time(p)));
    if e.end.is_none() {
        e.duration_ms = get("DURATION").and_then(|p| parse_duration_ms(&p.value));
    }
    // Fin avant le début (flux erronés) : ignorée.
    if let Some(end) = &e.end {
        if end.local() < start.local() && end.is_date() == start.is_date() {
            e.end = None;
        }
    }
    e.description = get("DESCRIPTION").map(|p| unescape(&p.value)).filter(|s| !s.trim().is_empty());
    e.location = get("LOCATION").map(|p| unescape(&p.value).trim().to_string()).filter(|s| !s.is_empty());
    e.join_url = props
        .iter()
        .find(|p| matches!(p.name.as_str(), "X-GOOGLE-CONFERENCE" | "X-MICROSOFT-SKYPETEAMSMEETINGURL" | "X-MICROSOFT-ONLINEMEETINGCONFLINK"))
        .map(|p| p.value.trim().to_string())
        .or_else(|| e.location.as_deref().and_then(find_join_url))
        .or_else(|| get("URL").map(|p| p.value.trim().to_string()).filter(|u| find_join_url(u).is_some()))
        .or_else(|| e.description.as_deref().and_then(find_join_url));
    e.rrule = get("RRULE").and_then(|p| RRule::parse(&p.value).ok());
    for p in props.iter().filter(|p| p.name == "RDATE") {
        e.rdates.extend(ctx.times(p));
    }
    for p in props.iter().filter(|p| p.name == "EXDATE") {
        e.exdates.extend(ctx.times(p));
    }
    let attendees: Vec<&Prop> = props.iter().filter(|p| p.name == "ATTENDEE").collect();
    e.attendees_count = attendees.len() as u32;
    if let Some(a) = attendees.iter().find(|a| {
        let addr = a.value.trim().trim_start_matches("mailto:").trim_start_matches("MAILTO:").to_lowercase();
        me.contains(&addr)
    }) {
        e.my_response = Response::parse(a.param("PARTSTAT").unwrap_or("needs-action"));
    } else if let Some(o) = get("ORGANIZER") {
        let addr = o.value.trim().trim_start_matches("mailto:").trim_start_matches("MAILTO:").to_lowercase();
        if me.contains(&addr) {
            e.my_response = Response::Accepted;
        }
    }
    let status = get("STATUS").map(|p| p.value.trim().to_ascii_uppercase()).unwrap_or_default();
    e.cancelled = status == "CANCELLED";
    e.updated_ms = get("LAST-MODIFIED").or_else(|| get("DTSTAMP")).and_then(|p| parse_ics_datetime(&p.value)).map(|(d, _, _)| d.and_utc().timestamp_millis());
    if let Some(cats) = get("CATEGORIES") {
        let c = unescape(&cats.value).to_lowercase();
        if c.contains("exam") || c.contains("examen") {
            e.kind = Some(crate::model::EventKind::Exam);
        } else if c.contains("assignment") || c.contains("devoir") {
            e.kind = Some(crate::model::EventKind::Deadline);
        }
    }
    if let Some(rid) = get("RECURRENCE-ID") {
        let ov = Override {
            recurrence_id: ctx.time(rid)?,
            cancelled: e.cancelled,
            start: Some(e.start.clone()),
            end: e.end.clone().or_else(|| e.duration_ms.map(|d| shift(&e.start, d))),
            title: Some(e.title.clone()),
            location: e.location.clone(),
            join_url: e.join_url.clone(),
        };
        return Some((e, Some(ov)));
    }
    Some((e, None))
}

fn shift(t: &EventTime, ms: i64) -> EventTime {
    match t {
        EventTime::Date { date } => EventTime::Date { date: *date + Duration::milliseconds(ms) },
        EventTime::DateTime { local, zone } => EventTime::DateTime { local: *local + Duration::milliseconds(ms), zone: zone.clone() },
    }
}

/// Écrit un événement simple en ICS (export d'un cours, tests).
pub fn write(events: &[Event], name: &str) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('\n', "\\n").replace(',', "\\,").replace(';', "\\;");
    let t = |p: &str, t: &EventTime| match t {
        EventTime::Date { date } => format!("{p};VALUE=DATE:{}", date.format("%Y%m%d")),
        EventTime::DateTime { local, zone: Zone::Utc } => format!("{p}:{}Z", local.format("%Y%m%dT%H%M%S")),
        EventTime::DateTime { local, zone: Zone::Named(n) } => format!("{p};TZID={n}:{}", local.format("%Y%m%dT%H%M%S")),
        EventTime::DateTime { local, .. } => format!("{p}:{}", local.format("%Y%m%dT%H%M%S")),
    };
    let mut out = vec!["BEGIN:VCALENDAR".to_string(), "VERSION:2.0".into(), "PRODID:-//Dowze Note//nb-calendar//FR".into(), format!("X-WR-CALNAME:{}", esc(name))];
    for e in events {
        out.push("BEGIN:VEVENT".into());
        out.push(format!("UID:{}", e.uid));
        out.push(format!("SUMMARY:{}", esc(&e.title)));
        out.push(t("DTSTART", &e.start));
        if let Some(end) = &e.end {
            out.push(t("DTEND", end));
        }
        if let Some(r) = &e.rrule {
            out.push(format!("RRULE:{r}"));
        }
        for x in &e.exdates {
            out.push(t("EXDATE", x));
        }
        if let Some(l) = &e.location {
            out.push(format!("LOCATION:{}", esc(l)));
        }
        out.push("END:VEVENT".into());
    }
    out.push("END:VCALENDAR".into());
    out.join("\r\n") + "\r\n"
}

// ------------------------------------------------------------------------- URL et récupération

/// Longueur maximale d'une URL de calendrier.
pub const MAX_URL_LEN: usize = 2048;

/// Règles de récupération d'un flux (écran 49 §4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchPolicy {
    /// Redirections suivies au plus (chacune doit rester en https).
    pub max_redirects: u32,
    /// Délai total.
    pub timeout_ms: u64,
    /// Taille maximale du corps.
    pub max_bytes: usize,
}

/// Valeurs de l'écran 49 : 5 redirections, 20 s, 5 Mo.
pub const FETCH_POLICY: FetchPolicy = FetchPolicy { max_redirects: 5, timeout_ms: 20_000, max_bytes: 5 * 1024 * 1024 };

/// Erreur du dialogue ICS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum IcsError {
    /// `calendarLinkInvalidUrl`.
    InvalidUrl,
    /// `calendarLinkNotACalendar` : la page n'est pas un flux ICS.
    NotACalendar,
    /// Trop gros.
    TooLarge,
    /// `calendarLinkConnectFailed` : réseau, délai, statut HTTP.
    FetchFailed { status: Option<u16> },
}

/// URL normalisée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedUrl {
    pub url: String,
    /// Hôte (« Connecté à {{host}} »).
    pub host: String,
}

/// Normalise l'URL saisie : rognée, 2 048 caractères au plus ; `https` ; `http` et `webcal`
/// réécrits en `https` ; sans schéma accepté si l'hôte contient un point.
pub fn normalize_url(input: &str) -> Result<NormalizedUrl, IcsError> {
    let s = input.trim();
    if s.is_empty() || s.len() > MAX_URL_LEN || s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(IcsError::InvalidUrl);
    }
    let lower = s.to_ascii_lowercase();
    let rest = if let Some(i) = lower.find("://") {
        let scheme = &lower[..i];
        if !matches!(scheme, "https" | "http" | "webcal" | "webcals") {
            return Err(IcsError::InvalidUrl);
        }
        &s[i + 3..]
    } else {
        s
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = if host_port.starts_with('[') { host_port.split(']').next().map(|h| format!("{h}]")).unwrap_or_default() } else { host_port.split(':').next().unwrap_or("").to_string() };
    let host = host.to_ascii_lowercase();
    let valid_host = !host.is_empty() && (host.contains('.') || host.starts_with('[')) && !host.starts_with('.') && !host.ends_with('.') && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '[' | ']' | ':'));
    if !valid_host {
        return Err(IcsError::InvalidUrl);
    }
    Ok(NormalizedUrl { url: format!("https://{rest}"), host })
}

/// Vrai si le corps ressemble à un calendrier ICS.
pub fn looks_like_ics(body: &[u8]) -> bool {
    let head = &body[..body.len().min(512)];
    let s = String::from_utf8_lossy(head);
    s.trim_start_matches('\u{feff}').trim_start().to_ascii_uppercase().starts_with("BEGIN:VCALENDAR")
}

/// Valide un flux récupéré et le lit.
pub fn check_fetched(status: u16, content_type: Option<&str>, body: &[u8], me: &[String]) -> Result<IcsCalendar, IcsError> {
    if !(200..300).contains(&status) {
        return Err(IcsError::FetchFailed { status: Some(status) });
    }
    if body.len() > FETCH_POLICY.max_bytes {
        return Err(IcsError::TooLarge);
    }
    if !looks_like_ics(body) {
        // Une page HTML (page de réglages du LMS au lieu du lien .ics) ou autre chose.
        let _ = content_type;
        return Err(IcsError::NotACalendar);
    }
    Ok(parse(&String::from_utf8_lossy(body), me))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EventKind, Persona};
    use chrono_tz::Europe::Paris;

    const SAMPLE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-CALNAME:Cours L2\r\nX-WR-TIMEZONE:Europe/Paris\r\n\
BEGIN:VTIMEZONE\r\nTZID:Romance Standard Time\r\nBEGIN:STANDARD\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n\
BEGIN:VEVENT\r\nUID:chim-101\r\nSUMMARY:Chimie\\, amphi A\r\nDTSTART;TZID=Romance Standard Time:20261102T100000\r\nDTEND;TZID=Romance Standard Time:20261102T111500\r\n\
RRULE:FREQ=WEEKLY;BYDAY=MO,WE;UNTIL=20261231T000000Z\r\nEXDATE;TZID=Romance Standard Time:20261111T100000\r\nLOCATION:Amphi A\r\nDESCRIPTION:Lien : https://zoom.us/j/123\r\n  456 suite\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:chim-101\r\nRECURRENCE-ID;TZID=Romance Standard Time:20261104T100000\r\nSUMMARY:Chimie (salle B)\r\nDTSTART;TZID=Romance Standard Time:20261104T140000\r\nDTEND;TZID=Romance Standard Time:20261104T151500\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:exam-1\r\nSUMMARY:Partiel de chimie\r\nDTSTART;VALUE=DATE:20261214\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nSUMMARY:Sans UID\r\nDTSTART:20261120T130000Z\r\nDURATION:PT45M\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:broken\r\nSUMMARY:Pas de début\r\nEND:VEVENT\r\n\
garbage line without colon\r\nEND:VCALENDAR\r\n";

    #[test]
    fn parses_series_exceptions_and_zones() {
        let cal = parse(SAMPLE, &[]);
        assert_eq!(cal.name.as_deref(), Some("Cours L2"));
        assert_eq!(cal.events.len(), 3);
        assert!(cal.skipped >= 2);
        let chim = &cal.events[0];
        assert_eq!(chim.title, "Chimie, amphi A");
        assert_eq!(chim.overrides.len(), 1);
        assert_eq!(chim.join_url.as_deref(), Some("https://zoom.us/j/123"));
        let from = crate::rrule::parse_ics_datetime("20261101T000000Z").unwrap().0.and_utc().timestamp_millis();
        let to = crate::rrule::parse_ics_datetime("20261115T000000Z").unwrap().0.and_utc().timestamp_millis();
        let occ = chim.occurrences(from, to, Paris, Persona::Student);
        // 2, 4 (déplacé à 14 h), 9 nov. ; le 11 est exclu.
        let starts: Vec<String> = occ.iter().map(|o| crate::time::utc(o.start_ms).with_timezone(&Paris).format("%d %H:%M").to_string()).collect();
        assert_eq!(starts, ["02 10:00", "04 14:00", "09 10:00"]);
        assert_eq!(occ[1].title, "Chimie (salle B)");
        let exam = &cal.events[1];
        assert_eq!(exam.effective_kind(Persona::Student), EventKind::Exam);
        let nouid = &cal.events[2];
        assert!(nouid.uid.starts_with("nouid-"));
        assert_eq!(nouid.occurrences(0, i64::MAX / 2, Paris, Persona::Student)[0].end_ms - nouid.occurrences(0, i64::MAX / 2, Paris, Persona::Student)[0].start_ms, 45 * 60_000);
        // Relecture identique.
        assert_eq!(parse(SAMPLE, &[]).events, cal.events);
    }

    #[test]
    fn writes_and_reads_back() {
        let cal = parse(SAMPLE, &[]);
        let text = write(&cal.events[1..2], "Export");
        let back = parse(&text, &[]);
        assert_eq!(back.events[0].start, cal.events[1].start);
        assert_eq!(back.name.as_deref(), Some("Export"));
    }

    #[test]
    fn url_rules() {
        assert_eq!(normalize_url(" webcal://canvas.example.edu/feeds/calendars/user_x.ics ").unwrap().url, "https://canvas.example.edu/feeds/calendars/user_x.ics");
        assert_eq!(normalize_url("http://a.b/c").unwrap().url, "https://a.b/c");
        let n = normalize_url("lms.univ.fr/cal.ics").unwrap();
        assert_eq!((n.url.as_str(), n.host.as_str()), ("https://lms.univ.fr/cal.ics", "lms.univ.fr"));
        assert_eq!(normalize_url("localhost/cal.ics"), Err(IcsError::InvalidUrl));
        assert_eq!(normalize_url("ftp://a.b/c"), Err(IcsError::InvalidUrl));
        assert_eq!(normalize_url(&format!("https://a.b/{}", "x".repeat(2050))), Err(IcsError::InvalidUrl));
        assert_eq!(check_fetched(200, Some("text/html"), b"<!doctype html><html>", &[]), Err(IcsError::NotACalendar));
        assert_eq!(check_fetched(404, None, b"", &[]), Err(IcsError::FetchFailed { status: Some(404) }));
        assert_eq!(parse_duration_ms("P1DT2H"), Some(26 * 3_600_000));
        assert_eq!(parse_duration_ms("-PT15M"), Some(-15 * 60_000));
    }

    #[test]
    fn my_partstat() {
        let t = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:m\nSUMMARY:Revue\nDTSTART:20261120T130000Z\nATTENDEE;PARTSTAT=DECLINED;CN=Moi:mailto:Moi@Example.com\nATTENDEE:mailto:b@example.com\nEND:VEVENT\nEND:VCALENDAR\n";
        let cal = parse(t, &["moi@example.com".into()]);
        assert_eq!(cal.events[0].my_response, Response::Declined);
        assert_eq!(cal.events[0].attendees_count, 2);
    }
}

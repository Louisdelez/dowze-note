//! Fuseaux et conversions d'heure locale.
//!
//! * Les noms IANA sont résolus par `chrono-tz` ; les noms Windows (Microsoft Graph, Outlook,
//!   exports ICS d'Exchange) par une table de correspondance (sous-ensemble courant du fichier
//!   CLDR `windowsZones.xml`) ; les préfixes `/mozilla.org/…/` et les guillemets sont ignorés.
//! * Une heure locale inexistante (trou du passage à l'heure d'été) est décalée vers l'avant de la
//!   durée du trou (RFC 5545 §3.3.5) ; une heure ambiguë prend la première occurrence.
//! * Une heure « flottante » (sans fuseau) est interprétée dans le fuseau de l'utilisateur.

use chrono::{DateTime, Datelike, Duration, FixedOffset, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

/// Millisecondes dans une journée.
pub const DAY_MS: i64 = 86_400_000;
/// Millisecondes dans une minute.
pub const MINUTE_MS: i64 = 60_000;

/// Fuseau d'une heure d'événement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Zone {
    /// UTC (`…Z`).
    Utc,
    /// Fuseau IANA (`Europe/Paris`).
    Named(String),
    /// Décalage fixe en secondes à l'est de UTC (VTIMEZONE non reconnu).
    Fixed(i32),
    /// Heure flottante : fuseau de l'utilisateur.
    Floating,
}

impl Zone {
    /// Fuseau depuis un TZID ICS ou un nom Windows / IANA ; `None` si inconnu.
    pub fn from_tzid(tzid: &str) -> Option<Zone> {
        let t = tzid.trim().trim_matches('"');
        if t.is_empty() {
            return None;
        }
        if t.eq_ignore_ascii_case("utc") || t.eq_ignore_ascii_case("z") || t.eq_ignore_ascii_case("gmt") || t == "Etc/UTC" {
            return Some(Zone::Utc);
        }
        resolve_tz(t).map(|tz| Zone::Named(tz.name().to_string()))
    }

    /// Heure UTC (ms) d'une heure locale dans ce fuseau (`user` : fuseau des heures flottantes).
    pub fn to_utc_ms(&self, local: NaiveDateTime, user: Tz) -> i64 {
        match self {
            Zone::Utc => local.and_utc().timestamp_millis(),
            Zone::Fixed(secs) => local.and_utc().timestamp_millis() - i64::from(*secs) * 1000,
            Zone::Named(n) => local_to_utc_ms(local, resolve_tz(n).unwrap_or(user)),
            Zone::Floating => local_to_utc_ms(local, user),
        }
    }

    /// Heure locale (dans ce fuseau) d'un instant UTC (ms).
    pub fn to_local(&self, ms: i64, user: Tz) -> NaiveDateTime {
        match self {
            Zone::Utc => utc(ms).naive_utc(),
            Zone::Fixed(secs) => utc(ms).naive_utc() + Duration::seconds(i64::from(*secs)),
            Zone::Named(n) => utc(ms).with_timezone(&resolve_tz(n).unwrap_or(user)).naive_local(),
            Zone::Floating => utc(ms).with_timezone(&user).naive_local(),
        }
    }
}

/// Plus grand instant manipulé (31 déc. 9999) ; les bornes « infinies » y sont ramenées.
pub const MAX_MS: i64 = 253_402_300_799_000;
/// Plus petit instant manipulé (1er janv. 1000).
pub const MIN_MS: i64 = -30_610_224_000_000;

/// Instant UTC depuis des millisecondes epoch (borné à [`MIN_MS`, `MAX_MS`]).
pub fn utc(ms: i64) -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp_millis(ms.clamp(MIN_MS, MAX_MS)).unwrap_or_default()
}

/// Résout un nom de fuseau (IANA, Windows, préfixe Mozilla, alias courants).
pub fn resolve_tz(name: &str) -> Option<Tz> {
    let n = name.trim().trim_matches('"');
    if let Ok(tz) = n.parse::<Tz>() {
        return Some(tz);
    }
    // `/mozilla.org/20050126_1/Europe/Paris`, `/citadel.org/…/Europe/Paris`.
    if n.starts_with('/') {
        let parts: Vec<&str> = n.split('/').filter(|p| !p.is_empty()).collect();
        for k in (1..=3.min(parts.len())).rev() {
            let cand = parts[parts.len() - k..].join("/");
            if let Ok(tz) = cand.parse::<Tz>() {
                return Some(tz);
            }
        }
    }
    if let Some(iana) = windows_zone(n) {
        return iana.parse::<Tz>().ok();
    }
    // « (UTC+01:00) Brussels, Copenhagen, Madrid, Paris » : nom d'affichage d'Outlook.
    if let Some(rest) = n.strip_prefix("(UTC").or_else(|| n.strip_prefix("(GMT")) {
        let city = rest.split(')').nth(1).unwrap_or("").split(',').map(str::trim);
        for c in city {
            if let Some(iana) = city_zone(c) {
                return iana.parse::<Tz>().ok();
            }
        }
    }
    None
}

/// Correspondance Windows → IANA (zones « 001 » de CLDR, sous-ensemble courant).
pub fn windows_zone(name: &str) -> Option<&'static str> {
    const MAP: &[(&str, &str)] = &[
        ("Dateline Standard Time", "Etc/GMT+12"),
        ("UTC-11", "Etc/GMT+11"),
        ("Hawaiian Standard Time", "Pacific/Honolulu"),
        ("Alaskan Standard Time", "America/Anchorage"),
        ("Pacific Standard Time (Mexico)", "America/Tijuana"),
        ("Pacific Standard Time", "America/Los_Angeles"),
        ("US Mountain Standard Time", "America/Phoenix"),
        ("Mountain Standard Time (Mexico)", "America/Mazatlan"),
        ("Mountain Standard Time", "America/Denver"),
        ("Central America Standard Time", "America/Guatemala"),
        ("Central Standard Time (Mexico)", "America/Mexico_City"),
        ("Central Standard Time", "America/Chicago"),
        ("Canada Central Standard Time", "America/Regina"),
        ("SA Pacific Standard Time", "America/Bogota"),
        ("Eastern Standard Time (Mexico)", "America/Cancun"),
        ("Eastern Standard Time", "America/New_York"),
        ("US Eastern Standard Time", "America/Indianapolis"),
        ("Venezuela Standard Time", "America/Caracas"),
        ("Atlantic Standard Time", "America/Halifax"),
        ("SA Western Standard Time", "America/La_Paz"),
        ("Pacific SA Standard Time", "America/Santiago"),
        ("Newfoundland Standard Time", "America/St_Johns"),
        ("E. South America Standard Time", "America/Sao_Paulo"),
        ("Argentina Standard Time", "America/Buenos_Aires"),
        ("SA Eastern Standard Time", "America/Cayenne"),
        ("Greenland Standard Time", "America/Godthab"),
        ("Montevideo Standard Time", "America/Montevideo"),
        ("UTC-02", "Etc/GMT+2"),
        ("Azores Standard Time", "Atlantic/Azores"),
        ("Cape Verde Standard Time", "Atlantic/Cape_Verde"),
        ("UTC", "Etc/UTC"),
        ("Coordinated Universal Time", "Etc/UTC"),
        ("GMT Standard Time", "Europe/London"),
        ("Greenwich Standard Time", "Atlantic/Reykjavik"),
        ("Morocco Standard Time", "Africa/Casablanca"),
        ("W. Europe Standard Time", "Europe/Berlin"),
        ("Central Europe Standard Time", "Europe/Budapest"),
        ("Romance Standard Time", "Europe/Paris"),
        ("Central European Standard Time", "Europe/Warsaw"),
        ("W. Central Africa Standard Time", "Africa/Lagos"),
        ("GTB Standard Time", "Europe/Bucharest"),
        ("Middle East Standard Time", "Asia/Beirut"),
        ("Egypt Standard Time", "Africa/Cairo"),
        ("E. Europe Standard Time", "Europe/Chisinau"),
        ("South Africa Standard Time", "Africa/Johannesburg"),
        ("FLE Standard Time", "Europe/Kiev"),
        ("Israel Standard Time", "Asia/Jerusalem"),
        ("Jordan Standard Time", "Asia/Amman"),
        ("Arabic Standard Time", "Asia/Baghdad"),
        ("Turkey Standard Time", "Europe/Istanbul"),
        ("Arab Standard Time", "Asia/Riyadh"),
        ("Russian Standard Time", "Europe/Moscow"),
        ("E. Africa Standard Time", "Africa/Nairobi"),
        ("Iran Standard Time", "Asia/Tehran"),
        ("Arabian Standard Time", "Asia/Dubai"),
        ("Azerbaijan Standard Time", "Asia/Baku"),
        ("Georgian Standard Time", "Asia/Tbilisi"),
        ("Afghanistan Standard Time", "Asia/Kabul"),
        ("West Asia Standard Time", "Asia/Tashkent"),
        ("Pakistan Standard Time", "Asia/Karachi"),
        ("India Standard Time", "Asia/Calcutta"),
        ("Sri Lanka Standard Time", "Asia/Colombo"),
        ("Nepal Standard Time", "Asia/Katmandu"),
        ("Central Asia Standard Time", "Asia/Almaty"),
        ("Bangladesh Standard Time", "Asia/Dhaka"),
        ("Myanmar Standard Time", "Asia/Rangoon"),
        ("SE Asia Standard Time", "Asia/Bangkok"),
        ("China Standard Time", "Asia/Shanghai"),
        ("Singapore Standard Time", "Asia/Singapore"),
        ("Taipei Standard Time", "Asia/Taipei"),
        ("W. Australia Standard Time", "Australia/Perth"),
        ("Tokyo Standard Time", "Asia/Tokyo"),
        ("Korea Standard Time", "Asia/Seoul"),
        ("Cen. Australia Standard Time", "Australia/Adelaide"),
        ("AUS Central Standard Time", "Australia/Darwin"),
        ("E. Australia Standard Time", "Australia/Brisbane"),
        ("AUS Eastern Standard Time", "Australia/Sydney"),
        ("West Pacific Standard Time", "Pacific/Port_Moresby"),
        ("Tasmania Standard Time", "Australia/Hobart"),
        ("New Zealand Standard Time", "Pacific/Auckland"),
        ("Fiji Standard Time", "Pacific/Fiji"),
        ("Tonga Standard Time", "Pacific/Tongatapu"),
        ("Samoa Standard Time", "Pacific/Apia"),
    ];
    MAP.iter().find(|(w, _)| w.eq_ignore_ascii_case(name)).map(|(_, i)| *i)
}

fn city_zone(city: &str) -> Option<&'static str> {
    const MAP: &[(&str, &str)] = &[
        ("Paris", "Europe/Paris"),
        ("Brussels", "Europe/Brussels"),
        ("Madrid", "Europe/Madrid"),
        ("Amsterdam", "Europe/Amsterdam"),
        ("Berlin", "Europe/Berlin"),
        ("London", "Europe/London"),
        ("Dublin", "Europe/Dublin"),
        ("Rome", "Europe/Rome"),
        ("Zurich", "Europe/Zurich"),
        ("Bern", "Europe/Zurich"),
        ("Eastern Time (US & Canada)", "America/New_York"),
        ("Central Time (US & Canada)", "America/Chicago"),
        ("Mountain Time (US & Canada)", "America/Denver"),
        ("Pacific Time (US & Canada)", "America/Los_Angeles"),
        ("Tokyo", "Asia/Tokyo"),
        ("Sydney", "Australia/Sydney"),
    ];
    MAP.iter().find(|(c, _)| c.eq_ignore_ascii_case(city)).map(|(_, i)| *i)
}

/// Heure UTC (ms) d'une heure locale dans `tz` (trou → décalée ; ambiguë → la première).
pub fn local_to_utc_ms(local: NaiveDateTime, tz: Tz) -> i64 {
    match tz.from_local_datetime(&local) {
        LocalResult::Single(t) => t.timestamp_millis(),
        LocalResult::Ambiguous(a, _) => a.timestamp_millis(),
        LocalResult::None => {
            // Trou : on prend le décalage d'avant le trou (RFC 5545), ce qui avance l'heure.
            let before = local - Duration::hours(3);
            let off = tz.offset_from_local_datetime(&before).earliest().map(|o| o.fix().local_minus_utc()).unwrap_or(0);
            local.and_utc().timestamp_millis() - i64::from(off) * 1000
        }
    }
}

/// Date locale (dans `tz`) d'un instant.
pub fn local_date(ms: i64, tz: Tz) -> NaiveDate {
    utc(ms).with_timezone(&tz).date_naive()
}

/// Début (UTC ms) de la journée locale qui contient `ms`, décalée de `offset_days`.
pub fn day_start_ms(ms: i64, tz: Tz, offset_days: i64) -> i64 {
    let d = local_date(ms, tz) + Duration::days(offset_days);
    local_to_utc_ms(d.and_time(NaiveTime::MIN), tz)
}

/// Décalage UTC (secondes) de `tz` à l'instant `ms`.
pub fn offset_secs(ms: i64, tz: Tz) -> i32 {
    tz.offset_from_utc_datetime(&utc(ms).naive_utc()).fix().local_minus_utc()
}

/// Fuseau fixe à partir d'un décalage.
pub fn fixed(secs: i32) -> FixedOffset {
    FixedOffset::east_opt(secs).unwrap_or(FixedOffset::east_opt(0).unwrap())
}

/// Jour de la semaine, 0 = lundi.
pub fn weekday_index(w: Weekday) -> u32 {
    w.num_days_from_monday()
}

/// Libellé court d'un jour de la semaine dans la langue globale (« lun »).
pub fn weekday_short(w: Weekday) -> String {
    nb_i18n::current().weekday(w.num_days_from_monday() + 1, false)
}

/// Date courte dans la langue globale (« 12 oct. », « Oct 12 »).
pub fn short_date(d: NaiveDate) -> String {
    nb_i18n::current().format_date(d.year(), d.month(), d.day(), d.weekday().num_days_from_monday() + 1, nb_i18n::DateStyle::Short)
}

/// Date longue dans la langue globale (« 12 oct. 2026 »).
pub fn long_date(d: NaiveDate) -> String {
    nb_i18n::current().format_date(d.year(), d.month(), d.day(), d.weekday().num_days_from_monday() + 1, nb_i18n::DateStyle::Long)
}

/// Jour, date courte et jour de la semaine (« ven. 13 nov. »).
pub fn weekday_date(d: NaiveDate) -> String {
    nb_i18n::current().format_date(d.year(), d.month(), d.day(), d.weekday().num_days_from_monday() + 1, nb_i18n::DateStyle::Weekday)
}

/// Heure « 09:30 ».
pub fn hhmm(t: NaiveTime) -> String {
    format!("{:02}:{:02}", t.hour(), t.minute())
}

/// Lit « HH:MM » ou « HH:MM:SS ».
pub fn parse_hhmm(s: &str) -> Option<NaiveTime> {
    let s = s.trim();
    NaiveTime::parse_from_str(s, "%H:%M").or_else(|_| NaiveTime::parse_from_str(s, "%H:%M:%S")).ok()
}

/// Lit « AAAA-MM-JJ ».
pub fn parse_ymd(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_iana_windows_mozilla() {
        assert_eq!(resolve_tz("Europe/Paris"), Some(chrono_tz::Europe::Paris));
        assert_eq!(resolve_tz("Romance Standard Time"), Some(chrono_tz::Europe::Paris));
        assert_eq!(resolve_tz("\"/mozilla.org/20050126_1/Europe/Berlin\""), Some(chrono_tz::Europe::Berlin));
        assert_eq!(resolve_tz("(UTC+01:00) Brussels, Copenhagen, Madrid, Paris"), Some(chrono_tz::Europe::Brussels));
        assert_eq!(resolve_tz("Nowhere/Land"), None);
        assert_eq!(Zone::from_tzid("UTC"), Some(Zone::Utc));
    }

    #[test]
    fn dst_gap_and_overlap() {
        let tz = chrono_tz::Europe::Paris;
        // 29 mars 2026 02:30 n'existe pas à Paris : 03:30 CEST = 01:30 UTC.
        let gap = NaiveDate::from_ymd_opt(2026, 3, 29).unwrap().and_hms_opt(2, 30, 0).unwrap();
        assert_eq!(utc(local_to_utc_ms(gap, tz)).naive_utc(), NaiveDate::from_ymd_opt(2026, 3, 29).unwrap().and_hms_opt(1, 30, 0).unwrap());
        // 25 oct. 2026 02:30 existe deux fois : la première (CEST) = 00:30 UTC.
        let amb = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap().and_hms_opt(2, 30, 0).unwrap();
        assert_eq!(utc(local_to_utc_ms(amb, tz)).naive_utc(), NaiveDate::from_ymd_opt(2026, 10, 25).unwrap().and_hms_opt(0, 30, 0).unwrap());
    }
}

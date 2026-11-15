//! Règles de récurrence RFC 5545 (`RRULE`), écrites ici (pas de dépendance) pour rester légères
//! en wasm.
//!
//! Pris en charge : `FREQ` (`YEARLY` → `MINUTELY`), `INTERVAL`, `COUNT`, `UNTIL` (date, date-heure
//! UTC ou flottante), `BYDAY` (avec rang : `2MO`, `-1FR`), `BYMONTHDAY` (négatifs compris),
//! `BYMONTH`, `BYYEARDAY`, `BYSETPOS`, `BYHOUR`, `BYMINUTE`, `WKST`. `BYWEEKNO` et `BYSECOND`
//! sont lus mais ignorés (rares dans les agendas réels).
//!
//! Le développement se fait en **heure locale** du fuseau de l'événement (un cours à 9 h reste à
//! 9 h après le passage à l'heure d'été), comme l'exige la RFC ; la conversion en UTC est faite
//! par l'appelant ([`crate::model::Event::occurrences`]).

use std::fmt;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Plafond d'occurrences produites par un développement (protection contre les règles infinies).
pub const MAX_INSTANCES: usize = 20_000;
/// Plafond de périodes parcourues.
const MAX_PERIODS: usize = 200_000;

/// Fréquence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Freq {
    Minutely,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Freq {
    fn parse(s: &str) -> Option<Freq> {
        Some(match s.to_ascii_uppercase().as_str() {
            "MINUTELY" | "SECONDLY" => Freq::Minutely,
            "HOURLY" => Freq::Hourly,
            "DAILY" => Freq::Daily,
            "WEEKLY" => Freq::Weekly,
            "MONTHLY" => Freq::Monthly,
            "YEARLY" => Freq::Yearly,
            _ => return None,
        })
    }
    fn as_str(self) -> &'static str {
        match self {
            Freq::Minutely => "MINUTELY",
            Freq::Hourly => "HOURLY",
            Freq::Daily => "DAILY",
            Freq::Weekly => "WEEKLY",
            Freq::Monthly => "MONTHLY",
            Freq::Yearly => "YEARLY",
        }
    }
}

/// Fin de la règle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Until {
    /// Date (incluse).
    Date(NaiveDate),
    /// Instant UTC (ms, inclus).
    Utc(i64),
    /// Heure locale flottante (incluse).
    Local(NaiveDateTime),
}

/// Règle de récurrence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RRule {
    pub freq: Freq,
    pub interval: u32,
    pub count: Option<u32>,
    pub until: Option<Until>,
    /// `(rang, jour)` : `2MO` → `(Some(2), Mon)`.
    pub by_day: Vec<(Option<i32>, Weekday)>,
    pub by_month_day: Vec<i32>,
    pub by_month: Vec<u32>,
    pub by_year_day: Vec<i32>,
    pub by_set_pos: Vec<i32>,
    pub by_hour: Vec<u32>,
    pub by_minute: Vec<u32>,
    pub wkst: Weekday,
}

/// Erreur de lecture d'une règle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RRuleError(pub String);

impl fmt::Display for RRuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RRULE invalide : {}", self.0)
    }
}

impl std::error::Error for RRuleError {}

fn weekday(s: &str) -> Option<Weekday> {
    Some(match s.to_ascii_uppercase().as_str() {
        "MO" => Weekday::Mon,
        "TU" => Weekday::Tue,
        "WE" => Weekday::Wed,
        "TH" => Weekday::Thu,
        "FR" => Weekday::Fri,
        "SA" => Weekday::Sat,
        "SU" => Weekday::Sun,
        _ => return None,
    })
}

/// Code RFC d'un jour (`MO`).
pub fn weekday_code(w: Weekday) -> &'static str {
    ["MO", "TU", "WE", "TH", "FR", "SA", "SU"][w.num_days_from_monday() as usize]
}

/// Lit une date ou date-heure ICS (`20261113`, `20261113T090000`, `20261113T090000Z`), aussi en
/// forme étendue (`2026-11-13T09:00:00Z`). Renvoie la date-heure locale et vrai si UTC.
pub fn parse_ics_datetime(s: &str) -> Option<(NaiveDateTime, bool, bool)> {
    let s = s.trim();
    let utc = s.ends_with('Z') || s.ends_with('z');
    let core: String = s.trim_end_matches(['Z', 'z']).chars().filter(|c| *c != '-' && *c != ':').collect();
    let (d, t) = match core.split_once(['T', 't']) {
        Some((d, t)) => (d, Some(t)),
        None => (core.as_str(), None),
    };
    if d.len() != 8 {
        return None;
    }
    let date = NaiveDate::from_ymd_opt(d[0..4].parse().ok()?, d[4..6].parse().ok()?, d[6..8].parse().ok()?)?;
    match t {
        None => Some((date.and_time(NaiveTime::MIN), utc, true)),
        Some(t) => {
            let t = t.split(['.', ',']).next().unwrap_or("");
            if t.len() < 4 {
                return None;
            }
            let h = t[0..2].parse().ok()?;
            let m = t[2..4].parse().ok()?;
            let sec = if t.len() >= 6 { t[4..6].parse().ok()? } else { 0 };
            Some((date.and_time(NaiveTime::from_hms_opt(h, m, sec.min(59))?), utc, false))
        }
    }
}

impl RRule {
    /// Règle hebdomadaire sur des jours donnés.
    pub fn weekly(days: &[Weekday]) -> RRule {
        RRule { by_day: days.iter().map(|d| (None, *d)).collect(), ..RRule::new(Freq::Weekly) }
    }

    /// Règle vide d'une fréquence.
    pub fn new(freq: Freq) -> RRule {
        RRule {
            freq,
            interval: 1,
            count: None,
            until: None,
            by_day: Vec::new(),
            by_month_day: Vec::new(),
            by_month: Vec::new(),
            by_year_day: Vec::new(),
            by_set_pos: Vec::new(),
            by_hour: Vec::new(),
            by_minute: Vec::new(),
            wkst: Weekday::Mon,
        }
    }

    /// Lit une règle (`FREQ=WEEKLY;BYDAY=MO,WE`), avec ou sans préfixe `RRULE:`. Les parties
    /// inconnues sont ignorées ; seule `FREQ` est obligatoire.
    pub fn parse(s: &str) -> Result<RRule, RRuleError> {
        let s = s.trim();
        let s = s.strip_prefix("RRULE:").or_else(|| s.strip_prefix("rrule:")).unwrap_or(s);
        let mut freq = None;
        let mut r = RRule::new(Freq::Daily);
        let ints = |v: &str| -> Vec<i32> { v.split(',').filter_map(|x| x.trim().trim_start_matches('+').parse().ok()).collect() };
        for part in s.split(';').filter(|p| !p.trim().is_empty()) {
            let Some((k, v)) = part.split_once('=') else { continue };
            let v = v.trim();
            match k.trim().to_ascii_uppercase().as_str() {
                "FREQ" => freq = Freq::parse(v),
                "INTERVAL" => r.interval = v.parse::<u32>().unwrap_or(1).max(1),
                "COUNT" => r.count = v.parse().ok(),
                "UNTIL" => {
                    r.until = parse_ics_datetime(v).map(|(dt, utc, date_only)| {
                        if date_only {
                            Until::Date(dt.date())
                        } else if utc {
                            Until::Utc(dt.and_utc().timestamp_millis())
                        } else {
                            Until::Local(dt)
                        }
                    })
                }
                "BYDAY" => {
                    for d in v.split(',') {
                        let d = d.trim();
                        if d.len() < 2 {
                            continue;
                        }
                        let (ord, code) = d.split_at(d.len() - 2);
                        if let Some(w) = weekday(code) {
                            let ord = ord.trim_start_matches('+');
                            let o = if ord.is_empty() { None } else { ord.parse::<i32>().ok().filter(|n| *n != 0) };
                            r.by_day.push((o, w));
                        }
                    }
                }
                "BYMONTHDAY" => r.by_month_day = ints(v).into_iter().filter(|d| *d != 0 && d.abs() <= 31).collect(),
                "BYMONTH" => r.by_month = ints(v).into_iter().filter(|m| (1..=12).contains(m)).map(|m| m as u32).collect(),
                "BYYEARDAY" => r.by_year_day = ints(v).into_iter().filter(|d| *d != 0 && d.abs() <= 366).collect(),
                "BYSETPOS" => r.by_set_pos = ints(v).into_iter().filter(|d| *d != 0).collect(),
                "BYHOUR" => r.by_hour = ints(v).into_iter().filter(|h| (0..24).contains(h)).map(|h| h as u32).collect(),
                "BYMINUTE" => r.by_minute = ints(v).into_iter().filter(|m| (0..60).contains(m)).map(|m| m as u32).collect(),
                "WKST" => r.wkst = weekday(v).unwrap_or(Weekday::Mon),
                _ => {}
            }
        }
        r.freq = freq.ok_or_else(|| RRuleError(format!("FREQ absente dans « {s} »")))?;
        Ok(r)
    }

    /// Vrai si la règle produit un nombre fini d'occurrences.
    pub fn is_finite(&self) -> bool {
        self.count.is_some() || self.until.is_some()
    }

    /// Développe la règle à partir de `dtstart` (heure locale). Les occurrences sont triées ;
    /// `dtstart` est toujours la première (RFC 5545 : elle compte dans `COUNT` même si elle ne
    /// respecte pas la règle). On s'arrête après `stop` (heure locale, exclue), à `COUNT`, à
    /// `UNTIL` (`to_utc` convertit une heure locale en instant UTC pour `UNTIL` en UTC), ou au
    /// plafond [`MAX_INSTANCES`].
    pub fn expand(&self, dtstart: NaiveDateTime, stop: NaiveDateTime, to_utc: &dyn Fn(NaiveDateTime) -> i64) -> Vec<NaiveDateTime> {
        let mut out = Vec::new();
        let within_until = |t: NaiveDateTime| match self.until {
            None => true,
            Some(Until::Date(d)) => t.date() <= d,
            Some(Until::Local(l)) => t <= l,
            Some(Until::Utc(ms)) => to_utc(t) <= ms,
        };
        let mut emitted = 0u32;
        // DTSTART est la première occurrence.
        if within_until(dtstart) {
            if dtstart < stop {
                out.push(dtstart);
            }
            emitted += 1;
        } else {
            return out;
        }
        if self.count.is_some_and(|c| emitted >= c) {
            return out;
        }
        let interval = i64::from(self.interval.max(1));
        let week_start = dtstart.date() - Duration::days(i64::from((7 + dtstart.weekday().num_days_from_monday() - self.wkst.num_days_from_monday()) % 7));
        let month0 = i64::from(dtstart.year()) * 12 + i64::from(dtstart.month0());
        for k in 0..MAX_PERIODS as i64 {
            let mut cands = self.period_candidates(dtstart, k * interval, week_start, month0);
            if cands.is_empty() {
                if self.period_start(dtstart, k * interval, week_start, month0).is_none_or(|p| p >= stop) {
                    break;
                }
                continue;
            }
            cands.sort();
            cands.dedup();
            if !self.by_set_pos.is_empty() {
                let n = cands.len() as i32;
                let mut picked: Vec<NaiveDateTime> =
                    self.by_set_pos.iter().filter_map(|p| if *p > 0 { cands.get((*p - 1) as usize).copied() } else { usize::try_from(n + *p).ok().and_then(|i| cands.get(i).copied()) }).collect();
                picked.sort();
                picked.dedup();
                cands = picked;
            }
            let first = cands[0];
            for c in cands {
                if c <= dtstart {
                    continue;
                }
                if !within_until(c) {
                    return out;
                }
                if c >= stop {
                    return out;
                }
                out.push(c);
                emitted += 1;
                if self.count.is_some_and(|n| emitted >= n) || out.len() >= MAX_INSTANCES {
                    return out;
                }
            }
            if first >= stop {
                break;
            }
        }
        out
    }

    fn period_start(&self, dtstart: NaiveDateTime, off: i64, week_start: NaiveDate, month0: i64) -> Option<NaiveDateTime> {
        Some(match self.freq {
            Freq::Minutely => dtstart + Duration::minutes(off),
            Freq::Hourly => dtstart + Duration::hours(off),
            Freq::Daily => dtstart + Duration::days(off),
            Freq::Weekly => (week_start + Duration::weeks(off)).and_time(NaiveTime::MIN),
            Freq::Monthly => {
                let m = month0 + off;
                NaiveDate::from_ymd_opt(i32::try_from(m.div_euclid(12)).ok()?, (m.rem_euclid(12) + 1) as u32, 1)?.and_time(NaiveTime::MIN)
            }
            Freq::Yearly => NaiveDate::from_ymd_opt(dtstart.year().checked_add(i32::try_from(off).ok()?)?, 1, 1)?.and_time(NaiveTime::MIN),
        })
    }

    fn times(&self, dtstart: NaiveDateTime) -> Vec<NaiveTime> {
        if self.by_hour.is_empty() && self.by_minute.is_empty() {
            return vec![dtstart.time()];
        }
        let hours = if self.by_hour.is_empty() { vec![dtstart.hour()] } else { self.by_hour.clone() };
        let mins = if self.by_minute.is_empty() { vec![dtstart.minute()] } else { self.by_minute.clone() };
        let mut v: Vec<NaiveTime> = hours.iter().flat_map(|h| mins.iter().filter_map(move |m| NaiveTime::from_hms_opt(*h, *m, dtstart.second()))).collect();
        v.sort();
        v
    }

    fn day_filter(&self, d: NaiveDate, check_weekday: bool) -> bool {
        if !self.by_month.is_empty() && !self.by_month.contains(&d.month()) {
            return false;
        }
        if !self.by_month_day.is_empty() {
            let dim = days_in_month(d.year(), d.month()) as i32;
            let day = d.day() as i32;
            if !self.by_month_day.iter().any(|m| *m == day || dim + 1 + *m == day) {
                return false;
            }
        }
        if check_weekday && !self.by_day.is_empty() && !self.by_day.iter().any(|(_, w)| *w == d.weekday()) {
            return false;
        }
        true
    }

    fn period_candidates(&self, dtstart: NaiveDateTime, off: i64, week_start: NaiveDate, month0: i64) -> Vec<NaiveDateTime> {
        let with_times = |dates: Vec<NaiveDate>| -> Vec<NaiveDateTime> {
            let times = self.times(dtstart);
            dates.into_iter().flat_map(|d| times.iter().map(move |t| d.and_time(*t))).collect()
        };
        match self.freq {
            Freq::Minutely | Freq::Hourly => {
                let t = self.period_start(dtstart, off, week_start, month0).unwrap_or(dtstart);
                let ok = self.day_filter(t.date(), true) && (self.by_hour.is_empty() || self.by_hour.contains(&t.hour())) && (self.freq == Freq::Hourly || self.by_minute.is_empty() || self.by_minute.contains(&t.minute()));
                if ok {
                    vec![t]
                } else {
                    Vec::new()
                }
            }
            Freq::Daily => {
                let d = dtstart.date() + Duration::days(off);
                if self.day_filter(d, true) {
                    with_times(vec![d])
                } else {
                    Vec::new()
                }
            }
            Freq::Weekly => {
                let ws = week_start + Duration::weeks(off);
                let days: Vec<Weekday> = if self.by_day.is_empty() { vec![dtstart.weekday()] } else { self.by_day.iter().map(|(_, w)| *w).collect() };
                let dates = days
                    .into_iter()
                    .map(|w| ws + Duration::days(i64::from((7 + w.num_days_from_monday() - self.wkst.num_days_from_monday()) % 7)))
                    .filter(|d| self.by_month.is_empty() || self.by_month.contains(&d.month()))
                    .collect();
                with_times(dates)
            }
            Freq::Monthly => {
                let m = month0 + off;
                let (Ok(y), mo) = (i32::try_from(m.div_euclid(12)), (m.rem_euclid(12) + 1) as u32) else { return Vec::new() };
                if !self.by_month.is_empty() && !self.by_month.contains(&mo) {
                    return Vec::new();
                }
                with_times(self.month_candidates(y, mo, dtstart))
            }
            Freq::Yearly => {
                let Some(y) = i32::try_from(off).ok().and_then(|o| dtstart.year().checked_add(o)) else { return Vec::new() };
                with_times(self.year_candidates(y, dtstart))
            }
        }
    }

    fn month_candidates(&self, y: i32, m: u32, dtstart: NaiveDateTime) -> Vec<NaiveDate> {
        let dim = days_in_month(y, m);
        if !self.by_month_day.is_empty() {
            return self
                .by_month_day
                .iter()
                .filter_map(|d| {
                    let day = if *d > 0 { *d } else { dim as i32 + 1 + *d };
                    if day < 1 {
                        return None;
                    }
                    NaiveDate::from_ymd_opt(y, m, day as u32)
                })
                .filter(|d| self.by_day.is_empty() || self.by_day.iter().any(|(_, w)| *w == d.weekday()))
                .collect();
        }
        if !self.by_day.is_empty() {
            let all: Vec<NaiveDate> = (1..=dim).filter_map(|d| NaiveDate::from_ymd_opt(y, m, d)).collect();
            return pick_weekdays(&all, &self.by_day);
        }
        NaiveDate::from_ymd_opt(y, m, dtstart.day()).into_iter().collect()
    }

    fn year_candidates(&self, y: i32, dtstart: NaiveDateTime) -> Vec<NaiveDate> {
        let Some(jan1) = NaiveDate::from_ymd_opt(y, 1, 1) else { return Vec::new() };
        let ylen = if NaiveDate::from_ymd_opt(y, 2, 29).is_some() { 366 } else { 365 };
        if !self.by_year_day.is_empty() {
            return self
                .by_year_day
                .iter()
                .filter_map(|d| {
                    let n = if *d > 0 { *d - 1 } else { ylen + *d };
                    (0..ylen).contains(&n).then(|| jan1 + Duration::days(i64::from(n)))
                })
                .filter(|d| self.by_month.is_empty() || self.by_month.contains(&d.month()))
                .filter(|d| self.by_day.is_empty() || self.by_day.iter().any(|(_, w)| *w == d.weekday()))
                .collect();
        }
        if !self.by_month.is_empty() {
            return self
                .by_month
                .iter()
                .flat_map(|m| {
                    if self.by_month_day.is_empty() && self.by_day.is_empty() {
                        NaiveDate::from_ymd_opt(y, *m, dtstart.day()).into_iter().collect()
                    } else {
                        self.month_candidates(y, *m, dtstart)
                    }
                })
                .collect();
        }
        if !self.by_month_day.is_empty() {
            return (1..=12).flat_map(|m| self.month_candidates(y, m, dtstart)).collect();
        }
        if !self.by_day.is_empty() {
            let all: Vec<NaiveDate> = (0..ylen).map(|i| jan1 + Duration::days(i64::from(i))).collect();
            return pick_weekdays(&all, &self.by_day);
        }
        NaiveDate::from_ymd_opt(y, dtstart.month(), dtstart.day()).into_iter().collect()
    }
}

/// Jours d'une période qui correspondent à `BYDAY` (avec rang relatif à la période).
fn pick_weekdays(all: &[NaiveDate], by_day: &[(Option<i32>, Weekday)]) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    for (ord, w) in by_day {
        let matching: Vec<NaiveDate> = all.iter().copied().filter(|d| d.weekday() == *w).collect();
        match ord {
            None => out.extend(matching),
            Some(n) if *n > 0 => out.extend(matching.get((*n - 1) as usize)),
            Some(n) => out.extend(usize::try_from(matching.len() as i32 + *n).ok().and_then(|i| matching.get(i))),
        }
    }
    out
}

/// Nombre de jours d'un mois.
pub fn days_in_month(y: i32, m: u32) -> u32 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    NaiveDate::from_ymd_opt(ny, nm, 1).and_then(|d| d.pred_opt()).map(|d| d.day()).unwrap_or(30)
}

impl fmt::Display for RRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = vec![format!("FREQ={}", self.freq.as_str())];
        if self.interval > 1 {
            parts.push(format!("INTERVAL={}", self.interval));
        }
        if let Some(c) = self.count {
            parts.push(format!("COUNT={c}"));
        }
        match self.until {
            Some(Until::Date(d)) => parts.push(format!("UNTIL={}", d.format("%Y%m%d"))),
            Some(Until::Utc(ms)) => parts.push(format!("UNTIL={}", crate::time::utc(ms).format("%Y%m%dT%H%M%SZ"))),
            Some(Until::Local(l)) => parts.push(format!("UNTIL={}", l.format("%Y%m%dT%H%M%S"))),
            None => {}
        }
        let join = |v: Vec<String>| v.join(",");
        if !self.by_day.is_empty() {
            parts.push(format!("BYDAY={}", join(self.by_day.iter().map(|(o, w)| format!("{}{}", o.map(|n| n.to_string()).unwrap_or_default(), weekday_code(*w))).collect())));
        }
        if !self.by_month_day.is_empty() {
            parts.push(format!("BYMONTHDAY={}", join(self.by_month_day.iter().map(|d| d.to_string()).collect())));
        }
        if !self.by_month.is_empty() {
            parts.push(format!("BYMONTH={}", join(self.by_month.iter().map(|d| d.to_string()).collect())));
        }
        if !self.by_year_day.is_empty() {
            parts.push(format!("BYYEARDAY={}", join(self.by_year_day.iter().map(|d| d.to_string()).collect())));
        }
        if !self.by_set_pos.is_empty() {
            parts.push(format!("BYSETPOS={}", join(self.by_set_pos.iter().map(|d| d.to_string()).collect())));
        }
        if !self.by_hour.is_empty() {
            parts.push(format!("BYHOUR={}", join(self.by_hour.iter().map(|d| d.to_string()).collect())));
        }
        if !self.by_minute.is_empty() {
            parts.push(format!("BYMINUTE={}", join(self.by_minute.iter().map(|d| d.to_string()).collect())));
        }
        if self.wkst != Weekday::Mon {
            parts.push(format!("WKST={}", weekday_code(self.wkst)));
        }
        f.write_str(&parts.join(";"))
    }
}

impl Serialize for RRule {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for RRule {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        RRule::parse(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dt(s: &str) -> NaiveDateTime {
        parse_ics_datetime(s).unwrap().0
    }

    fn run(rule: &str, start: &str, stop: &str) -> Vec<String> {
        let r = RRule::parse(rule).unwrap();
        r.expand(dt(start), dt(stop), &|t| t.and_utc().timestamp_millis()).iter().map(|t| t.format("%Y%m%dT%H%M").to_string()).collect()
    }

    #[test]
    fn weekly_byday_count() {
        // Lun/mer à 10:00, 5 occurrences, depuis le lundi 2 nov. 2026.
        assert_eq!(
            run("FREQ=WEEKLY;BYDAY=MO,WE;COUNT=5", "20261102T100000", "20271231T000000"),
            ["20261102T1000", "20261104T1000", "20261109T1000", "20261111T1000", "20261116T1000"]
        );
    }

    #[test]
    fn biweekly_until_inclusive() {
        assert_eq!(run("FREQ=WEEKLY;INTERVAL=2;UNTIL=20261130T090000Z", "20261102T090000", "20271231T000000"), ["20261102T0900", "20261116T0900", "20261130T0900"]);
    }

    #[test]
    fn monthly_last_friday_and_setpos() {
        assert_eq!(run("FREQ=MONTHLY;BYDAY=-1FR;COUNT=3", "20261030T140000", "20271231T000000"), ["20261030T1400", "20261127T1400", "20261225T1400"]);
        // Dernier jour ouvré du mois.
        assert_eq!(run("FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1;COUNT=3", "20261130T090000", "20271231T000000"), ["20261130T0900", "20261231T0900", "20270129T0900"]);
    }

    #[test]
    fn monthly_31st_skips_short_months() {
        assert_eq!(run("FREQ=MONTHLY;COUNT=3", "20260131T080000", "20271231T000000"), ["20260131T0800", "20260331T0800", "20260531T0800"]);
        assert_eq!(run("FREQ=MONTHLY;BYMONTHDAY=-1;COUNT=3", "20260131T080000", "20271231T000000"), ["20260131T0800", "20260228T0800", "20260331T0800"]);
    }

    #[test]
    fn yearly_thanksgiving_and_daily_weekdays() {
        assert_eq!(run("FREQ=YEARLY;BYMONTH=11;BYDAY=4TH;COUNT=2", "20261126T120000", "20301231T000000"), ["20261126T1200", "20271125T1200"]);
        assert_eq!(run("FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR", "20261113T090000", "20261118T000000"), ["20261113T0900", "20261116T0900", "20261117T0900"]);
    }

    #[test]
    fn stop_bound_and_roundtrip() {
        assert_eq!(run("FREQ=DAILY", "20261113T090000", "20261115T090000").len(), 2);
        let r = RRule::parse("RRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=1MO,-1FR;UNTIL=20261231;WKST=SU").unwrap();
        assert_eq!(RRule::parse(&r.to_string()).unwrap(), r);
        assert!(RRule::parse("BYDAY=MO").is_err());
    }
}

//! Timezone, DST, and RFC 5545 recurrence engine built on `jiff` and `rrule`.
//! Never hand-rolls IANA timezone offsets or RRULE recurrence arithmetic.

use crate::models::{Event, EventOccurrence};
use jiff::civil::{Date, DateTime};
use jiff::tz::{Disambiguation, TimeZone};
use jiff::{Span, Timestamp, Zoned};
use rrule::RRuleSet;
use std::collections::{HashMap, HashSet};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum TimeError {
    #[error("Invalid timezone '{0}': {1}")]
    InvalidTimezone(String, String),
    #[error("Invalid timestamp '{0}': {1}")]
    InvalidTimestamp(String, String),
    #[error("Invalid recurrence rule '{0}': {1}")]
    InvalidRRule(String, String),
}

pub type TimeResult<T> = Result<T, TimeError>;

/// Resolves an IANA timezone ID (falling back to UTC if "FLOATING" is resolved without display tz).
pub fn resolve_tz(tz_name: &str) -> TimeResult<TimeZone> {
    if tz_name.eq_ignore_ascii_case("UTC") || tz_name.eq_ignore_ascii_case("Z") {
        return Ok(TimeZone::UTC);
    }
    TimeZone::get(tz_name)
        .map_err(|e| TimeError::InvalidTimezone(tz_name.to_string(), e.to_string()))
}

/// Converts a civil wall-clock datetime in a given IANA timezone to a `Zoned` instant using
/// RFC 5545-compatible DST disambiguation (gaps shift forward; folds choose first occurrence).
pub fn resolve_local_datetime(dt: DateTime, tz_name: &str) -> TimeResult<Zoned> {
    let tz = resolve_tz(tz_name)?;
    tz.to_ambiguous_zoned(dt)
        .disambiguate(Disambiguation::Compatible)
        .map_err(|e| TimeError::InvalidTimestamp(dt.to_string(), e.to_string()))
}

/// Converts an RFC 3339 instant into another IANA timezone and returns formatted `HH:MM` + ISO string.
pub fn convert_instant_to_tz(rfc3339: &str, target_tz: &str) -> TimeResult<(String, String)> {
    let ts: Timestamp = rfc3339.parse().map_err(|e: jiff::Error| {
        TimeError::InvalidTimestamp(rfc3339.to_string(), e.to_string())
    })?;
    let tz = resolve_tz(target_tz)?;
    let zoned = ts.to_zoned(tz);
    let hm = format!("{:02}:{:02}", zoned.hour(), zoned.minute());
    Ok((hm, zoned.to_string()))
}

/// Parses an RFC 3339 instant or `YYYY-MM-DD` date into UTC epoch milliseconds.
pub fn parse_epoch_ms(ts_or_date: &str, is_all_day: bool) -> TimeResult<i64> {
    if is_all_day {
        let d: Date =
            ts_or_date
                .get(..10)
                .unwrap_or(ts_or_date)
                .parse()
                .map_err(|e: jiff::Error| {
                    TimeError::InvalidTimestamp(ts_or_date.to_string(), e.to_string())
                })?;
        let z = d
            .at(0, 0, 0, 0)
            .to_zoned(TimeZone::UTC)
            .map_err(|e| TimeError::InvalidTimestamp(ts_or_date.to_string(), e.to_string()))?;
        return Ok(z.timestamp().as_millisecond());
    }
    if let Ok(ts) = ts_or_date.parse::<Timestamp>() {
        return Ok(ts.as_millisecond());
    }
    // Floating civil datetime without offset (e.g. "2026-12-15T08:00:00")
    let dt: DateTime = ts_or_date.parse().map_err(|e: jiff::Error| {
        TimeError::InvalidTimestamp(ts_or_date.to_string(), e.to_string())
    })?;
    let z = dt
        .to_zoned(TimeZone::UTC)
        .map_err(|e| TimeError::InvalidTimestamp(ts_or_date.to_string(), e.to_string()))?;
    Ok(z.timestamp().as_millisecond())
}

/// Expands a set of stored events (single, all-day, floating, recurring masters, and exception rows)
/// into concrete `EventOccurrence` instances intersecting `[window_start_ms, window_end_ms]`.
pub fn expand_events_in_window(
    events: &[Event],
    window_start_ms: i64,
    window_end_ms: i64,
    display_tz: &str,
) -> TimeResult<Vec<EventOccurrence>> {
    let disp_tz = resolve_tz(display_tz)?;

    // Collect exception overrides keyed by (master_id, original_start_epoch_ms_or_str)
    let mut overridden_keys: HashSet<(String, String)> = HashSet::new();
    for ev in events {
        if let (Some(master), Some(orig)) =
            (&ev.recurrence_master_id, &ev.recurrence_original_start)
        {
            overridden_keys.insert((master.clone(), orig.clone()));
            if let Ok(ms) = parse_epoch_ms(orig, ev.is_all_day) {
                overridden_keys.insert((master.clone(), ms.to_string()));
            }
        }
    }

    let mut out = Vec::new();
    for ev in events {
        if ev.deleted_at.is_some() {
            continue;
        }
        if let Some(ref rrule_str) = ev.rrule {
            let expanded = expand_recurring_event(
                ev,
                rrule_str,
                window_start_ms,
                window_end_ms,
                &disp_tz,
                &overridden_keys,
            )?;
            out.extend(expanded);
        } else {
            let (s_ms, e_ms, s_ts, e_ts) = if ev.timezone == "FLOATING" && !ev.is_all_day {
                project_floating_event(ev, &disp_tz)?
            } else {
                (
                    ev.start_epoch_ms,
                    ev.end_epoch_ms,
                    ev.start_ts.clone(),
                    ev.end_ts.clone(),
                )
            };
            if s_ms <= window_end_ms && e_ms >= window_start_ms {
                out.push(EventOccurrence {
                    event_id: ev.id.clone(),
                    calendar_id: ev.calendar_id.clone(),
                    title: ev.title.clone(),
                    start_ts: s_ts.clone(),
                    end_ts: e_ts,
                    start_epoch_ms: s_ms,
                    end_epoch_ms: e_ms,
                    timezone: ev.timezone.clone(),
                    is_all_day: ev.is_all_day,
                    is_recurring_instance: ev.recurrence_master_id.is_some(),
                    occurrence_start: ev.recurrence_original_start.clone().unwrap_or(s_ts),
                    location: ev.location.clone(),
                    video_url: ev.video_url.clone(),
                    video_provider: ev.video_provider.clone(),
                    status: ev.status.clone(),
                    is_mirrored_shadow: ev.is_mirrored_shadow,
                    custom_color: ev.custom_color.clone(),
                    emoji_badge: ev.emoji_badge.clone(),
                });
            }
        }
    }

    out.sort_by_key(|o| (o.start_epoch_ms, o.end_epoch_ms));
    Ok(out)
}

fn project_floating_event(
    ev: &Event,
    disp_tz: &TimeZone,
) -> TimeResult<(i64, i64, String, String)> {
    // Floating events store wall-clock ISO without offset or UTC placeholder; extract civil DateTime.
    let s_clean = ev.start_ts.trim_end_matches('Z');
    let e_clean = ev.end_ts.trim_end_matches('Z');
    let s_dt: DateTime =
        s_clean
            .get(..19)
            .unwrap_or(s_clean)
            .parse()
            .map_err(|e: jiff::Error| {
                TimeError::InvalidTimestamp(ev.start_ts.clone(), e.to_string())
            })?;
    let e_dt: DateTime = e_clean
        .get(..19)
        .unwrap_or(e_clean)
        .parse()
        .map_err(|e: jiff::Error| TimeError::InvalidTimestamp(ev.end_ts.clone(), e.to_string()))?;
    let sz = disp_tz
        .to_ambiguous_zoned(s_dt)
        .disambiguate(Disambiguation::Compatible)
        .map_err(|e| TimeError::InvalidTimestamp(ev.start_ts.clone(), e.to_string()))?;
    let ez = disp_tz
        .to_ambiguous_zoned(e_dt)
        .disambiguate(Disambiguation::Compatible)
        .map_err(|e| TimeError::InvalidTimestamp(ev.end_ts.clone(), e.to_string()))?;
    Ok((
        sz.timestamp().as_millisecond(),
        ez.timestamp().as_millisecond(),
        sz.timestamp().to_string(),
        ez.timestamp().to_string(),
    ))
}

fn expand_recurring_event(
    ev: &Event,
    rrule_str: &str,
    window_start_ms: i64,
    window_end_ms: i64,
    disp_tz: &TimeZone,
    overridden: &HashSet<(String, String)>,
) -> TimeResult<Vec<EventOccurrence>> {
    let duration_ms = (ev.end_epoch_ms - ev.start_epoch_ms).max(0);
    let tz_str = if ev.timezone == "FLOATING" {
        disp_tz.iana_name().unwrap_or("UTC")
    } else {
        ev.timezone.as_str()
    };

    // Build RFC 5545 RRuleSet string anchored in the event's IANA timezone so DST wall-clock time stays fixed!
    let start_ts_val = Timestamp::from_millisecond(ev.start_epoch_ms)
        .map_err(|e| TimeError::InvalidTimestamp(ev.start_ts.clone(), e.to_string()))?;
    let event_tz = resolve_tz(tz_str).unwrap_or(TimeZone::UTC);
    let start_zoned = start_ts_val.to_zoned(event_tz.clone());
    let dtstart_local = format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}",
        start_zoned.year(),
        start_zoned.month(),
        start_zoned.day(),
        start_zoned.hour(),
        start_zoned.minute(),
        start_zoned.second()
    );
    let clean_rrule = rrule_str.trim().trim_start_matches("RRULE:");
    let mut spec = if tz_str == "UTC" {
        format!("DTSTART:{dtstart_local}Z\nRRULE:{clean_rrule}")
    } else {
        format!("DTSTART;TZID={tz_str}:{dtstart_local}\nRRULE:{clean_rrule}")
    };

    for ex in &ev.exdates {
        if let Ok(ex_ms) = parse_epoch_ms(ex, ev.is_all_day) {
            if let Ok(ts) = Timestamp::from_millisecond(ex_ms) {
                let z = ts.to_zoned(event_tz.clone());
                let ex_fmt = format!(
                    "{:04}{:02}{:02}T{:02}{:02}{:02}",
                    z.year(),
                    z.month(),
                    z.day(),
                    z.hour(),
                    z.minute(),
                    z.second()
                );
                if tz_str == "UTC" {
                    spec.push_str(&format!("\nEXDATE:{ex_fmt}Z"));
                } else {
                    spec.push_str(&format!("\nEXDATE;TZID={tz_str}:{ex_fmt}"));
                }
            }
        }
    }

    let rset: RRuleSet = spec
        .parse()
        .map_err(|e| TimeError::InvalidRRule(clean_rrule.to_string(), format!("{e:?}")))?;

    // Hard anti-DoS cap of 2,000 instances per query window; skip occurrences before window_start - duration
    let mut results = Vec::new();
    let max_scan = 20_000usize;
    let max_emit = 2_000usize;
    let mut scanned = 0usize;

    for occ in rset.into_iter() {
        scanned += 1;
        if scanned > max_scan || results.len() >= max_emit {
            break;
        }
        let occ_ms = occ.timestamp_millis();
        if occ_ms > window_end_ms {
            break;
        }
        let occ_end_ms = occ_ms + duration_ms;
        if occ_end_ms < window_start_ms {
            continue;
        }
        let occ_rfc = Timestamp::from_millisecond(occ_ms)
            .map(|t| t.to_string())
            .unwrap_or_else(|_| occ.to_rfc3339());
        if overridden.contains(&(ev.id.clone(), occ_rfc.clone()))
            || overridden.contains(&(ev.id.clone(), occ_ms.to_string()))
        {
            continue;
        }
        let end_rfc = Timestamp::from_millisecond(occ_end_ms)
            .map(|t| t.to_string())
            .unwrap_or_else(|_| ev.end_ts.clone());
        let (s_str, e_str) = if ev.is_all_day {
            let sd = Timestamp::from_millisecond(occ_ms)
                .map(|t| t.to_zoned(TimeZone::UTC).date().to_string())
                .unwrap_or_else(|_| ev.start_ts.clone());
            let ed = Timestamp::from_millisecond(occ_end_ms)
                .map(|t| t.to_zoned(TimeZone::UTC).date().to_string())
                .unwrap_or_else(|_| ev.end_ts.clone());
            (sd, ed)
        } else {
            (occ_rfc.clone(), end_rfc)
        };
        results.push(EventOccurrence {
            event_id: ev.id.clone(),
            calendar_id: ev.calendar_id.clone(),
            title: ev.title.clone(),
            start_ts: s_str,
            end_ts: e_str,
            start_epoch_ms: occ_ms,
            end_epoch_ms: occ_end_ms,
            timezone: ev.timezone.clone(),
            is_all_day: ev.is_all_day,
            is_recurring_instance: true,
            occurrence_start: occ_rfc,
            location: ev.location.clone(),
            video_url: ev.video_url.clone(),
            video_provider: ev.video_provider.clone(),
            status: ev.status.clone(),
            is_mirrored_shadow: ev.is_mirrored_shadow,
            custom_color: ev.custom_color.clone(),
            emoji_badge: ev.emoji_badge.clone(),
        });
    }

    Ok(results)
}

/// Splits a recurring master event for a "this and following" edit at `split_start_ms`.
/// Returns `(truncated_original_master, new_following_master)`.
pub fn split_series_this_and_following(
    master: &Event,
    split_start_ms: i64,
    new_title: Option<String>,
    new_start_ms: Option<i64>,
    new_end_ms: Option<i64>,
) -> TimeResult<(Event, Event)> {
    let orig_rrule = master
        .rrule
        .as_deref()
        .ok_or_else(|| TimeError::InvalidRRule("none".into(), "event is not recurring".into()))?;

    // Truncate original RRULE with UNTIL = split_start - 1 second (UTC per RFC 5545)
    let until_ts = Timestamp::from_millisecond(split_start_ms - 1000)
        .map_err(|e| TimeError::InvalidTimestamp(split_start_ms.to_string(), e.to_string()))?;
    let until_z = until_ts.to_zoned(TimeZone::UTC);
    let until_fmt = format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        until_z.year(),
        until_z.month(),
        until_z.day(),
        until_z.hour(),
        until_z.minute(),
        until_z.second()
    );

    let stripped_parts: Vec<&str> = orig_rrule
        .trim_start_matches("RRULE:")
        .split(';')
        .filter(|p| !p.starts_with("UNTIL=") && !p.starts_with("COUNT="))
        .collect();
    let truncated_rrule = format!("{};UNTIL={}", stripped_parts.join(";"), until_fmt);

    let now = Timestamp::now().to_string();
    let mut updated_orig = master.clone();
    updated_orig.rrule = Some(truncated_rrule);
    updated_orig.local_version += 1;
    updated_orig.updated_at = now.clone();

    let dur = master.end_epoch_ms - master.start_epoch_ms;
    let ns = new_start_ms.unwrap_or(split_start_ms);
    let ne = new_end_ms.unwrap_or(ns + dur);
    let ns_ts = Timestamp::from_millisecond(ns)
        .map_err(|e| TimeError::InvalidTimestamp(ns.to_string(), e.to_string()))?;
    let ne_ts = Timestamp::from_millisecond(ne)
        .map_err(|e| TimeError::InvalidTimestamp(ne.to_string(), e.to_string()))?;

    let mut new_master = master.clone();
    new_master.id = Uuid::now_v7().to_string();
    new_master.remote_id = None;
    new_master.etag = None;
    new_master.ical_uid = format!("{}@diurn.local", new_master.id);
    new_master.title = new_title.unwrap_or_else(|| master.title.clone());
    new_master.start_epoch_ms = ns;
    new_master.end_epoch_ms = ne;
    new_master.start_ts = ns_ts.to_string();
    new_master.end_ts = ne_ts.to_string();
    new_master.exdates.clear();
    new_master.local_version = 1;
    new_master.updated_at = now;

    Ok((updated_orig, new_master))
}

/// Computes open time-slot proposals formatted cleanly across one or more timezones (Zero-Server Propose Times).
pub fn format_proposed_slots(slots: &[(i64, i64)], timezones: &[String]) -> TimeResult<String> {
    let mut lines = Vec::new();
    let tzs: Vec<(String, TimeZone)> = timezones
        .iter()
        .map(|name| Ok((name.clone(), resolve_tz(name)?)))
        .collect::<TimeResult<Vec<_>>>()?;
    if tzs.is_empty() {
        return Ok(String::new());
    }
    let mut abbrev_cache: HashMap<String, String> = HashMap::new();
    for (s_ms, e_ms) in slots {
        let s_ts = Timestamp::from_millisecond(*s_ms)
            .map_err(|e| TimeError::InvalidTimestamp(s_ms.to_string(), e.to_string()))?;
        let e_ts = Timestamp::from_millisecond(*e_ms)
            .map_err(|e| TimeError::InvalidTimestamp(e_ms.to_string(), e.to_string()))?;
        let mut parts = Vec::new();
        for (tz_name, tz) in &tzs {
            let sz = s_ts.to_zoned(tz.clone());
            let ez = e_ts.to_zoned(tz.clone());
            let label = abbrev_cache.entry(tz_name.clone()).or_insert_with(|| {
                tz_name
                    .split('/')
                    .next_back()
                    .unwrap_or(tz_name)
                    .replace('_', " ")
            });
            parts.push(format!(
                "{} {:02}:{:02}–{:02}:{:02} ({})",
                sz.date(),
                sz.hour(),
                sz.minute(),
                ez.hour(),
                ez.minute(),
                label
            ));
        }
        lines.push(format!("• {}", parts.join(" / ")));
    }
    Ok(lines.join("\n"))
}

/// Helper to add days safely to a civil date.
pub fn add_days(date: Date, days: i64) -> Date {
    date.checked_add(Span::new().days(days)).unwrap_or(date)
}

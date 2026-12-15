//! 100% offline, deterministic natural-language calendar & task parser.
//! Handles US, UK, and Indian English idioms in < 5 ms with zero AI dependencies.

use crate::time::{add_days, resolve_local_datetime, resolve_tz};
use jiff::civil::{Date, DateTime, Weekday};
use jiff::{Span, Timestamp};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenKind {
    TaskPrefix,
    Calendar,
    Alert,
    Video,
    Recurrence,
    Date,
    Time,
    Duration,
    Timezone,
    Location,
    Attendee,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenSpan {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub kind: TokenKind,
    pub confidence: u8,
    pub alternatives: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedIntent {
    pub title: String,
    pub start_ts: String,
    pub end_ts: String,
    pub start_epoch_ms: i64,
    pub end_epoch_ms: i64,
    pub all_day: bool,
    pub timezone: String,
    pub rrule: Option<String>,
    pub location: Option<String>,
    pub video_provider: Option<String>,
    pub calendar_hint: Option<String>,
    pub attendees: Vec<String>,
    pub remind_minutes_before: Option<i32>,
    pub is_task: bool,
    pub tokens: Vec<TokenSpan>,
    pub confidence: u8,
}

#[derive(Debug, Clone)]
pub struct ParseOptions {
    /// Reference instant ("now").
    pub reference_rfc3339: String,
    /// User's current IANA timezone (e.g. "Asia/Kolkata").
    pub user_timezone: String,
    /// Prefer DD/MM over MM/DD for numeric dates (true for India/UK/EU).
    pub day_first: bool,
    /// Default event duration in minutes when only a start time is provided.
    pub default_duration_minutes: i32,
    /// Byte offsets of spans explicitly dismissed by the user ("Treat as title text").
    pub dismissed_ranges: Vec<(usize, usize)>,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            reference_rfc3339: Timestamp::now().to_string(),
            user_timezone: "UTC".to_string(),
            day_first: true,
            default_duration_minutes: 60,
            dismissed_ranges: Vec::new(),
        }
    }
}

struct CompiledRegexes {
    task_prefix: Regex,
    calendar: Regex,
    alert: Regex,
    video: Regex,
    tz_abbrev: Regex,
    duration: Regex,
    // Recurrences
    rec_every_other: Regex,
    rec_every_n_weeks: Regex,
    rec_every_weekday: Regex,
    rec_every_day_week: Regex,
    rec_monthly_nth: Regex,
    rec_until: Regex,
    // Dates
    date_iso: Regex,
    date_dmy_slash: Regex,
    date_named_d_m: Regex,
    date_named_m_d: Regex,
    date_in_rel: Regex,
    date_rel_word: Regex,
    date_weekday: Regex,
    // Times
    time_range: Regex,
    time_half_quarter: Regex,
    time_single: Regex,
    time_word: Regex,
    // Location & Attendees
    location: Regex,
    attendee_with: Regex,
    email: Regex,
}

fn rx() -> &'static CompiledRegexes {
    static RX: OnceLock<CompiledRegexes> = OnceLock::new();
    RX.get_or_init(|| CompiledRegexes {
        task_prefix: Regex::new(r"(?i)^\s*(?:todo|task|reminder)\s*:\s*|^\s*remind\s+me\s+to\s+").unwrap(),
        calendar: Regex::new(r"(?:^|\s)[/#]([A-Za-z][A-Za-z0-9_-]{1,28})\b").unwrap(),
        alert: Regex::new(r"(?i)\b(?:remind(?:\s+me)?|alert|notify)\s+(\d+)\s*(m|min|mins|minute|minutes|h|hr|hrs|hour|hours|d|day|days)(?:\s+before)?\b").unwrap(),
        video: Regex::new(r"(?i)\b(?:(?:on|via|over)\s+)?(zoom|google\s+meet|gmeet|meet|ms\s+teams|microsoft\s+teams|teams|webex|jitsi(?:\s+meet)?|whereby|slack\s+huddle)\b").unwrap(),
        tz_abbrev: Regex::new(r"\b(IST|PST|PDT|EST|EDT|CST|CDT|MST|MDT|GMT|UTC|BST|CET|CEST|SGT|JST|AEST|AEDT)\b").unwrap(),
        duration: Regex::new(r"(?i)\bfor\s+(\d+(?:\.\d+)?)\s*(h|hr|hrs|hour|hours|m|min|mins|minute|minutes)\b").unwrap(),
        rec_every_other: Regex::new(r"(?i)\bevery\s+(?:other|2nd|second)\s+(day|week|month|year|monday|mon|tuesday|tue|tues|wednesday|wed|thursday|thu|thur|thurs|friday|fri|saturday|sat|sunday|sun)\b").unwrap(),
        rec_every_n_weeks: Regex::new(r"(?i)\bevery\s+(\d+)\s+(days?|weeks?|months?|years?)(?:\s+on\s+((?:mon(?:day)?|tue(?:sday)?|wed(?:nesday)?|thu(?:rsday)?|fri(?:day)?|sat(?:urday)?|sun(?:day)?)(?:\s*(?:,|and|&)\s*(?:mon(?:day)?|tue(?:sday)?|wed(?:nesday)?|thu(?:rsday)?|fri(?:day)?|sat(?:urday)?|sun(?:day)?))*))?\b").unwrap(),
        rec_every_weekday: Regex::new(r"(?i)\b(?:every\s+weekday|weekdays|mon\s*-\s*fri|monday\s+to\s+friday)\b").unwrap(),
        rec_every_day_week: Regex::new(r"(?i)\b(?:every\s+(day|week|month|year|morning|evening|monday|mon|tuesday|tue|tues|wednesday|wed|thursday|thu|thur|thurs|friday|fri|saturday|sat|sunday|sun)(?:\s*(?:,|and|&)\s*(monday|mon|tuesday|tue|tues|wednesday|wed|thursday|thu|thur|thurs|friday|fri|saturday|sat|sunday|sun))*|(daily|weekly|biweekly|fortnightly|monthly|yearly|annually))\b").unwrap(),
        rec_monthly_nth: Regex::new(r"(?i)\b(?:monthly|every\s+month)\s+on\s+(?:the\s+)?(\d{1,2})(?:st|nd|rd|th)?\b").unwrap(),
        rec_until: Regex::new(r"(?i)\buntil\s+(?:(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\s*(\d{1,2})?(?:,?\s*(\d{4}))?|(\d{4}-\d{2}-\d{2}))\b").unwrap(),
        date_iso: Regex::new(r"\b(\d{4})-(\d{2})-(\d{2})\b").unwrap(),
        date_dmy_slash: Regex::new(r"\b(\d{1,2})[/-](\d{1,2})(?:[/-](\d{2,4}))?\b").unwrap(),
        date_named_d_m: Regex::new(r"(?i)\b(?:on\s+)?(\d{1,2})(?:st|nd|rd|th)?\s+(?:of\s+)?(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)(?:,?\s*(\d{4}))?\b").unwrap(),
        date_named_m_d: Regex::new(r"(?i)\b(?:on\s+)?(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\s+(\d{1,2})(?:st|nd|rd|th)?(?:,?\s*(\d{4}))?\b").unwrap(),
        date_in_rel: Regex::new(r"(?i)\bin\s+(\d+)\s+(days?|weeks?|months?)\b").unwrap(),
        date_rel_word: Regex::new(r"(?i)\b(day\s+after\s+tomorrow|overmorrow|tomorrow|tmrw|tmr|today|tonight|end\s+of\s+week|eow)\b").unwrap(),
        date_weekday: Regex::new(r"(?i)\b(?:(this|next|coming)\s+)?(monday|mon|tuesday|tue|tues|wednesday|wed|thursday|thu|thur|thurs|friday|fri|saturday|sat|sunday|sun)\b").unwrap(),
        time_range: Regex::new(r"(?i)\b(?:from\s+)?(\d{1,2})(?:[:.](\d{2}))?\s*(am|pm)?\s*(?:-|–|—|to)\s*(\d{1,2})(?:[:.](\d{2}))?\s*(am|pm)?\b").unwrap(),
        time_half_quarter: Regex::new(r"(?i)\b(?:at\s+)?(half\s+past|quarter\s+past|quarter\s+to)\s+(\d{1,2})\s*(am|pm)?\b").unwrap(),
        time_single: Regex::new(r"(?i)\b(?:(?:at|by|@)\s+)?(\d{1,2})(?:[:.](\d{2}))\s*(am|pm)?\b|\b(?:(?:at|by|@)\s+)?(\d{1,2})\s*(am|pm)\b|\b(?:at|@)\s+(\d{1,2})\b").unwrap(),
        time_word: Regex::new(r"(?i)\b(?:at\s+|in\s+the\s+)?(noon|midday|midnight|eod|end\s+of\s+day|morning|afternoon|evening|night)\b").unwrap(),
        location: Regex::new(r"(?i)\b(?:at|@)\s+([A-Z][A-Za-z0-9'\-.,&]+(?:\s+[A-Z0-9][A-Za-z0-9'\-.,&]+){0,5})").unwrap(),
        attendee_with: Regex::new(r"(?i)\bwith\s+([A-Z][a-zA-Z]+(?:\s+(?:and|&)\s+[A-Z][a-zA-Z]+)*)").unwrap(),
        email: Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b").unwrap(),
    })
}

fn tz_abbrev_to_iana(abbr: &str) -> Option<&'static str> {
    match abbr {
        "IST" => Some("Asia/Kolkata"),
        "PST" | "PDT" => Some("America/Los_Angeles"),
        "EST" | "EDT" => Some("America/New_York"),
        "CST" | "CDT" => Some("America/Chicago"),
        "MST" | "MDT" => Some("America/Denver"),
        "GMT" | "BST" => Some("Europe/London"),
        "UTC" => Some("UTC"),
        "CET" | "CEST" => Some("Europe/Berlin"),
        "SGT" => Some("Asia/Singapore"),
        "JST" => Some("Asia/Tokyo"),
        "AEST" | "AEDT" => Some("Australia/Sydney"),
        _ => None,
    }
}

fn parse_month(s: &str) -> Option<i8> {
    match s.to_lowercase().get(..3)? {
        "jan" => Some(1),
        "feb" => Some(2),
        "mar" => Some(3),
        "apr" => Some(4),
        "may" => Some(5),
        "jun" => Some(6),
        "jul" => Some(7),
        "aug" => Some(8),
        "sep" => Some(9),
        "oct" => Some(10),
        "nov" => Some(11),
        "dec" => Some(12),
        _ => None,
    }
}

fn parse_weekday(s: &str) -> Option<(Weekday, &'static str)> {
    match s.to_lowercase().get(..3)? {
        "mon" => Some((Weekday::Monday, "MO")),
        "tue" => Some((Weekday::Tuesday, "TU")),
        "wed" => Some((Weekday::Wednesday, "WE")),
        "thu" => Some((Weekday::Thursday, "TH")),
        "fri" => Some((Weekday::Friday, "FR")),
        "sat" => Some((Weekday::Saturday, "SA")),
        "sun" => Some((Weekday::Sunday, "SU")),
        _ => None,
    }
}

fn normalize_video(raw: &str) -> String {
    match raw.to_lowercase().as_str() {
        "zoom" => "Zoom".into(),
        "google meet" | "gmeet" | "meet" => "Google Meet".into(),
        "teams" | "ms teams" | "microsoft teams" => "Microsoft Teams".into(),
        "webex" => "Webex".into(),
        "jitsi" | "jitsi meet" => "Jitsi Meet".into(),
        "whereby" => "Whereby".into(),
        "slack huddle" => "Slack Huddle".into(),
        other => other.to_string(),
    }
}

fn overlaps_any(start: usize, end: usize, ranges: &[(usize, usize)]) -> bool {
    ranges.iter().any(|&(s, e)| start < e && end > s)
}

fn mask_span(buf: &mut [u8], start: usize, end: usize) {
    let s = start.min(buf.len());
    let e = end.min(buf.len());
    for b in &mut buf[s..e] {
        *b = b'\x1f';
    }
}

/// Deterministically parses natural-language calendar or task input completely offline.
pub fn parse_natural_language(input: &str, opts: &ParseOptions) -> ParsedIntent {
    let r = rx();
    let ref_ts: Timestamp = opts
        .reference_rfc3339
        .parse()
        .unwrap_or_else(|_| Timestamp::now());
    let base_tz = resolve_tz(&opts.user_timezone).unwrap_or(jiff::tz::TimeZone::UTC);
    let ref_zoned = ref_ts.to_zoned(base_tz);
    let ref_date = ref_zoned.date();

    let mut work = input.as_bytes().to_vec();
    let mut consumed: Vec<(usize, usize)> = opts.dismissed_ranges.clone();
    for &(ds, de) in &opts.dismissed_ranges {
        mask_span(&mut work, ds, de);
    }
    let mut tokens: Vec<TokenSpan> = Vec::new();

    let mut is_task = false;
    let mut calendar_hint: Option<String> = None;
    let mut remind_minutes_before: Option<i32> = None;
    let mut video_provider: Option<String> = None;
    let mut target_tz = opts.user_timezone.clone();
    let mut rrule: Option<String> = None;
    let mut duration_minutes: Option<i32> = None;
    let mut parsed_date: Option<Date> = None;
    let mut start_hm: Option<(i8, i8)> = None;
    let mut end_hm: Option<(i8, i8)> = None;
    let mut location: Option<String> = None;
    let mut attendees: Vec<String> = Vec::new();
    let mut confidence: u8 = 95;

    // 1. Task prefix
    if let Some(m) = r.task_prefix.find(input) {
        if !overlaps_any(m.start(), m.end(), &consumed) {
            is_task = true;
            consumed.push((m.start(), m.end()));
            tokens.push(TokenSpan {
                start: m.start(),
                end: m.end(),
                text: m.as_str().trim().to_string(),
                kind: TokenKind::TaskPrefix,
                confidence: 99,
                alternatives: vec![],
            });
            mask_span(&mut work, m.start(), m.end());
        }
    }

    // 2. Calendar selector (/Work or #Personal)
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.calendar.captures(&s) {
            let full = caps.get(0).unwrap();
            let name = caps.get(1).unwrap();
            // Avoid matching date slashes like 15/12
            if !overlaps_any(full.start(), full.end(), &consumed) {
                calendar_hint = Some(name.as_str().to_string());
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().trim().to_string(),
                    kind: TokenKind::Calendar,
                    confidence: 98,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        }
    }

    // 3. Alert / Reminder offset
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.alert.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let n: i32 = caps[1].parse().unwrap_or(10);
                let unit = caps[2].to_lowercase();
                let mins = if unit.starts_with('h') {
                    n * 60
                } else if unit.starts_with('d') {
                    n * 1440
                } else {
                    n
                };
                remind_minutes_before = Some(mins);
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Alert,
                    confidence: 97,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        }
    }

    // 4. Video conferencing keyword
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.video.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                // Only treat bare "meet" as Google Meet if preceded by "on"/"via"/"over" or "google"
                let matched = full.as_str().to_lowercase();
                let is_bare_meet = matched == "meet";
                if !is_bare_meet {
                    video_provider = Some(normalize_video(&caps[1]));
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Video,
                        confidence: 96,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                }
            }
        }
    }

    // 5. Explicit emails -> attendees
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        for m in r.email.find_iter(&s) {
            if !overlaps_any(m.start(), m.end(), &consumed) {
                attendees.push(m.as_str().to_string());
                consumed.push((m.start(), m.end()));
                tokens.push(TokenSpan {
                    start: m.start(),
                    end: m.end(),
                    text: m.as_str().to_string(),
                    kind: TokenKind::Attendee,
                    confidence: 99,
                    alternatives: vec![],
                });
                mask_span(&mut work, m.start(), m.end());
            }
        }
    }

    // 6. Explicit Timezone abbreviation
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.tz_abbrev.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                if let Some(iana) = tz_abbrev_to_iana(&caps[1]) {
                    target_tz = iana.to_string();
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Timezone,
                        confidence: 95,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                }
            }
        }
    }

    // 7. Duration ("for 45 mins", "for 1.5 hrs")
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.duration.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let val: f64 = caps[1].parse().unwrap_or(1.0);
                let mins = if caps[2].to_lowercase().starts_with('h') {
                    (val * 60.0).round() as i32
                } else {
                    val.round() as i32
                };
                duration_minutes = Some(mins.max(5));
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Duration,
                    confidence: 96,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        }
    }

    // 8. Recurrence rules + optional "until <month/date>"
    let mut rec_until_suffix: Option<String> = None;
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.rec_until.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let until_date = if let Some(iso) = caps.get(4) {
                    iso.as_str().parse::<Date>().ok()
                } else if let Some(m_str) = caps.get(1) {
                    let month = parse_month(m_str.as_str()).unwrap_or(12);
                    let day = caps
                        .get(2)
                        .and_then(|d| d.as_str().parse::<i8>().ok())
                        .unwrap_or(1);
                    let mut year = caps
                        .get(3)
                        .and_then(|y| y.as_str().parse::<i16>().ok())
                        .unwrap_or(ref_date.year());
                    let cand = Date::new(year, month, day).unwrap_or(ref_date);
                    if caps.get(3).is_none() && cand < ref_date {
                        year += 1;
                    }
                    Date::new(year, month, day).ok()
                } else {
                    None
                };
                if let Some(ud) = until_date {
                    rec_until_suffix = Some(format!(
                        ";UNTIL={:04}{:02}{:02}T235959Z",
                        ud.year(),
                        ud.month(),
                        ud.day()
                    ));
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Recurrence,
                        confidence: 94,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                }
            }
        }
    }

    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.rec_monthly_nth.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let dom: i32 = caps[1].parse().unwrap_or(1).clamp(1, 31);
                rrule = Some(format!("FREQ=MONTHLY;BYMONTHDAY={dom}"));
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Recurrence,
                    confidence: 96,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        } else if let Some(caps) = r.rec_every_other.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let target = caps[1].to_lowercase();
                let rule = match target.as_str() {
                    "day" => "FREQ=DAILY;INTERVAL=2".to_string(),
                    "week" => "FREQ=WEEKLY;INTERVAL=2".to_string(),
                    "month" => "FREQ=MONTHLY;INTERVAL=2".to_string(),
                    "year" => "FREQ=YEARLY;INTERVAL=2".to_string(),
                    wd => {
                        if let Some((w, code)) = parse_weekday(wd) {
                            parsed_date = Some(next_weekday_on_or_after(ref_date, w, false));
                            format!("FREQ=WEEKLY;INTERVAL=2;BYDAY={code}")
                        } else {
                            "FREQ=WEEKLY;INTERVAL=2".to_string()
                        }
                    }
                };
                rrule = Some(rule);
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Recurrence,
                    confidence: 96,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        } else if let Some(caps) = r.rec_every_weekday.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                rrule = Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR".to_string());
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Recurrence,
                    confidence: 97,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        } else if let Some(caps) = r.rec_every_n_weeks.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let n: i32 = caps[1].parse().unwrap_or(1).max(1);
                let unit = caps[2].to_lowercase();
                let freq = if unit.starts_with('d') {
                    "DAILY"
                } else if unit.starts_with('w') {
                    "WEEKLY"
                } else if unit.starts_with('m') {
                    "MONTHLY"
                } else {
                    "YEARLY"
                };
                let mut rule = format!("FREQ={freq};INTERVAL={n}");
                if let Some(days_m) = caps.get(3) {
                    let codes: Vec<&str> = days_m
                        .as_str()
                        .split(|c: char| !c.is_alphabetic())
                        .filter_map(|w| parse_weekday(w).map(|(_, code)| code))
                        .collect();
                    if !codes.is_empty() {
                        rule.push_str(&format!(";BYDAY={}", codes.join(",")));
                    }
                }
                rrule = Some(rule);
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Recurrence,
                    confidence: 95,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        } else if let Some(caps) = r.rec_every_day_week.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let text_l = full.as_str().to_lowercase();
                let rule = if text_l == "daily" || text_l.contains("every day") {
                    "FREQ=DAILY".to_string()
                } else if text_l.contains("every morning") {
                    start_hm = Some((9, 0));
                    "FREQ=DAILY".to_string()
                } else if text_l.contains("every evening") {
                    start_hm = Some((18, 0));
                    "FREQ=DAILY".to_string()
                } else if text_l == "biweekly" || text_l == "fortnightly" {
                    "FREQ=WEEKLY;INTERVAL=2".to_string()
                } else if text_l == "weekly" || text_l == "every week" {
                    "FREQ=WEEKLY".to_string()
                } else if text_l == "monthly" || text_l == "every month" {
                    "FREQ=MONTHLY".to_string()
                } else if text_l == "yearly" || text_l == "annually" || text_l == "every year" {
                    "FREQ=YEARLY".to_string()
                } else {
                    let codes: Vec<(Weekday, &str)> = text_l
                        .split(|c: char| !c.is_alphabetic())
                        .filter_map(parse_weekday)
                        .collect();
                    if let Some((first_w, _)) = codes.first() {
                        parsed_date = Some(next_weekday_on_or_after(ref_date, *first_w, false));
                        let joined = codes.iter().map(|c| c.1).collect::<Vec<_>>().join(",");
                        format!("FREQ=WEEKLY;BYDAY={joined}")
                    } else {
                        "FREQ=WEEKLY".to_string()
                    }
                };
                rrule = Some(rule);
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Recurrence,
                    confidence: 96,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
            }
        }
    }

    if let (Some(ref mut rr), Some(until)) = (&mut rrule, rec_until_suffix) {
        rr.push_str(&until);
    }

    // 9. Date extraction (priority: ISO -> named dates -> numeric slash -> in N days/weeks -> relative words -> weekday)
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if parsed_date.is_none() {
            for caps in r.date_iso.captures_iter(&s) {
                let full = caps.get(0).unwrap();
                if overlaps_any(full.start(), full.end(), &consumed) {
                    continue;
                }
                if let (Ok(y), Ok(m), Ok(d)) = (
                    caps[1].parse::<i16>(),
                    caps[2].parse::<i8>(),
                    caps[3].parse::<i8>(),
                ) {
                    if let Ok(dt) = Date::new(y, m, d) {
                        parsed_date = Some(dt);
                        consumed.push((full.start(), full.end()));
                        tokens.push(TokenSpan {
                            start: full.start(),
                            end: full.end(),
                            text: full.as_str().to_string(),
                            kind: TokenKind::Date,
                            confidence: 99,
                            alternatives: vec![],
                        });
                        mask_span(&mut work, full.start(), full.end());
                        break;
                    }
                }
            }
        }
        if parsed_date.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            for caps in r.date_named_d_m.captures_iter(&s) {
                let full = caps.get(0).unwrap();
                if overlaps_any(full.start(), full.end(), &consumed) {
                    continue;
                }
                let d: i8 = caps[1].parse().unwrap_or(1);
                let m = parse_month(&caps[2]).unwrap_or(1);
                let mut y = caps
                    .get(3)
                    .and_then(|c| c.as_str().parse::<i16>().ok())
                    .unwrap_or(ref_date.year());
                if let Ok(mut dt) = Date::new(y, m, d) {
                    if caps.get(3).is_none() && dt < ref_date {
                        y += 1;
                        dt = Date::new(y, m, d).unwrap_or(dt);
                    }
                    parsed_date = Some(dt);
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Date,
                        confidence: 98,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                    break;
                }
            }
        }
        if parsed_date.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            for caps in r.date_named_m_d.captures_iter(&s) {
                let full = caps.get(0).unwrap();
                if overlaps_any(full.start(), full.end(), &consumed) {
                    continue;
                }
                let m = parse_month(&caps[1]).unwrap_or(1);
                let d: i8 = caps[2].parse().unwrap_or(1);
                let mut y = caps
                    .get(3)
                    .and_then(|c| c.as_str().parse::<i16>().ok())
                    .unwrap_or(ref_date.year());
                if let Ok(mut dt) = Date::new(y, m, d) {
                    if caps.get(3).is_none() && dt < ref_date {
                        y += 1;
                        dt = Date::new(y, m, d).unwrap_or(dt);
                    }
                    parsed_date = Some(dt);
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Date,
                        confidence: 98,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                    break;
                }
            }
        }
        if parsed_date.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            let sb = s.as_bytes();
            for caps in r.date_dmy_slash.captures_iter(&s) {
                let full = caps.get(0).unwrap();
                if overlaps_any(full.start(), full.end(), &consumed) {
                    continue;
                }
                // Do not match substrings inside 24h time ranges like "15:00-16:00"
                let prev_is_colon = full.start() > 0 && sb[full.start() - 1] == b':';
                let next_is_colon = full.end() < sb.len() && sb[full.end()] == b':';
                if prev_is_colon || next_is_colon {
                    continue;
                }
                let a: i8 = caps[1].parse().unwrap_or(0);
                let b: i8 = caps[2].parse().unwrap_or(0);
                if a == 0 || b == 0 {
                    continue;
                }
                let (d, m) = if opts.day_first {
                    if b <= 12 {
                        (a, b)
                    } else {
                        (b, a)
                    }
                } else if a <= 12 {
                    (b, a)
                } else {
                    (a, b)
                };
                let mut y = caps
                    .get(3)
                    .and_then(|c| c.as_str().parse::<i16>().ok())
                    .map(|yy| if yy < 100 { 2000 + yy } else { yy })
                    .unwrap_or(ref_date.year());
                if let Ok(mut dt) = Date::new(y, m, d) {
                    if caps.get(3).is_none() && dt < ref_date {
                        y += 1;
                        dt = Date::new(y, m, d).unwrap_or(dt);
                    }
                    parsed_date = Some(dt);
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Date,
                        confidence: 92,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                    break;
                }
            }
        }
        if parsed_date.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            for caps in r.date_in_rel.captures_iter(&s) {
                let full = caps.get(0).unwrap();
                if overlaps_any(full.start(), full.end(), &consumed) {
                    continue;
                }
                let n: i64 = caps[1].parse().unwrap_or(1);
                let unit = caps[2].to_lowercase();
                let dt = if unit.starts_with('d') {
                    add_days(ref_date, n)
                } else if unit.starts_with('w') {
                    add_days(ref_date, n * 7)
                } else {
                    ref_date
                        .checked_add(Span::new().months(n))
                        .unwrap_or(ref_date)
                };
                parsed_date = Some(dt);
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Date,
                    confidence: 97,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
                break;
            }
        }
        if parsed_date.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            for caps in r.date_rel_word.captures_iter(&s) {
                let full = caps.get(0).unwrap();
                if overlaps_any(full.start(), full.end(), &consumed) {
                    continue;
                }
                let w = caps[1].to_lowercase();
                let dt = if w.contains("day after") || w == "overmorrow" {
                    add_days(ref_date, 2)
                } else if w.starts_with("tmr") || w == "tomorrow" {
                    add_days(ref_date, 1)
                } else if w == "eow" || w.contains("end of week") {
                    next_weekday_on_or_after(ref_date, Weekday::Friday, false)
                } else {
                    if w == "tonight" && start_hm.is_none() {
                        start_hm = Some((20, 0));
                    }
                    ref_date
                };
                parsed_date = Some(dt);
                consumed.push((full.start(), full.end()));
                tokens.push(TokenSpan {
                    start: full.start(),
                    end: full.end(),
                    text: full.as_str().to_string(),
                    kind: TokenKind::Date,
                    confidence: 98,
                    alternatives: vec![],
                });
                mask_span(&mut work, full.start(), full.end());
                break;
            }
        }
        if parsed_date.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            for caps in r.date_weekday.captures_iter(&s) {
                let full = caps.get(0).unwrap();
                if overlaps_any(full.start(), full.end(), &consumed) {
                    continue;
                }
                if let Some((wd, _)) = parse_weekday(&caps[2]) {
                    let qual = caps.get(1).map(|m| m.as_str().to_lowercase());
                    let is_next = matches!(qual.as_deref(), Some("next"));
                    let nearest = next_weekday_on_or_after(ref_date, wd, false);
                    let strictly_next_week = add_days(nearest, 7);
                    // Resolve "next <day>": if day is already >= 2 days ahead in same week, use nearest;
                    // if today or tomorrow, advance to next week — and always provide the alternative date!
                    let chosen =
                        if is_next && (nearest == ref_date || nearest == add_days(ref_date, 1)) {
                            strictly_next_week
                        } else {
                            nearest
                        };
                    let alt = if chosen == nearest {
                        strictly_next_week
                    } else {
                        nearest
                    };
                    parsed_date = Some(chosen);
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Date,
                        confidence: if is_next { 88 } else { 96 },
                        alternatives: if is_next {
                            vec![alt.to_string()]
                        } else {
                            vec![]
                        },
                    });
                    mask_span(&mut work, full.start(), full.end());
                    break;
                }
            }
        }
    }

    // 10. Time extraction (priority: range -> half/quarter past/to -> single -> word)
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if start_hm.is_none() {
            if let Some(caps) = r.time_range.captures(&s) {
                let full = caps.get(0).unwrap();
                if !overlaps_any(full.start(), full.end(), &consumed) {
                    let sh_raw: i8 = caps[1].parse().unwrap_or(9);
                    let sm: i8 = caps
                        .get(2)
                        .and_then(|m| m.as_str().parse().ok())
                        .unwrap_or(0);
                    let ap1 = caps.get(3).map(|m| m.as_str().to_lowercase());
                    let eh_raw: i8 = caps[4].parse().unwrap_or(10);
                    let em: i8 = caps
                        .get(5)
                        .and_then(|m| m.as_str().parse().ok())
                        .unwrap_or(0);
                    let ap2 = caps.get(6).map(|m| m.as_str().to_lowercase());

                    let (sh, eh) =
                        resolve_hour_range(sh_raw, ap1.as_deref(), eh_raw, ap2.as_deref());
                    start_hm = Some((sh, sm));
                    end_hm = Some((eh, em));
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Time,
                        confidence: 98,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                }
            }
        }
        if start_hm.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            if let Some(caps) = r.time_half_quarter.captures(&s) {
                let full = caps.get(0).unwrap();
                if !overlaps_any(full.start(), full.end(), &consumed) {
                    let kind_w = caps[1].to_lowercase();
                    let mut h: i8 = caps[2].parse().unwrap_or(9);
                    let ap = caps.get(3).map(|m| m.as_str().to_lowercase());
                    h = resolve_single_hour(h, ap.as_deref());
                    let (fh, fm) = if kind_w.contains("half") {
                        (h, 30)
                    } else if kind_w.contains("past") {
                        (h, 15)
                    } else {
                        ((h + 23) % 24, 45)
                    };
                    start_hm = Some((fh, fm));
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Time,
                        confidence: 96,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                }
            }
        }
        if start_hm.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            if let Some(caps) = r.time_single.captures(&s) {
                let full = caps.get(0).unwrap();
                if !overlaps_any(full.start(), full.end(), &consumed) {
                    let (h_raw, m, ap) = if let Some(h1) = caps.get(1) {
                        (
                            h1.as_str().parse::<i8>().unwrap_or(9),
                            caps.get(2)
                                .and_then(|x| x.as_str().parse::<i8>().ok())
                                .unwrap_or(0),
                            caps.get(3).map(|x| x.as_str().to_lowercase()),
                        )
                    } else if let Some(h2) = caps.get(4) {
                        (
                            h2.as_str().parse::<i8>().unwrap_or(9),
                            0,
                            caps.get(5).map(|x| x.as_str().to_lowercase()),
                        )
                    } else {
                        (
                            caps.get(6)
                                .and_then(|x| x.as_str().parse::<i8>().ok())
                                .unwrap_or(9),
                            0,
                            None,
                        )
                    };
                    if h_raw <= 23 && m <= 59 {
                        let h = if caps.get(2).is_some() && ap.is_none() && h_raw >= 13 {
                            h_raw
                        } else {
                            resolve_single_hour(h_raw, ap.as_deref())
                        };
                        start_hm = Some((h, m));
                        let alts = if ap.is_none() && (1..=11).contains(&h_raw) {
                            vec![format!("{:02}:{:02}", (h + 12) % 24, m)]
                        } else {
                            vec![]
                        };
                        consumed.push((full.start(), full.end()));
                        tokens.push(TokenSpan {
                            start: full.start(),
                            end: full.end(),
                            text: full.as_str().to_string(),
                            kind: TokenKind::Time,
                            confidence: if alts.is_empty() { 97 } else { 88 },
                            alternatives: alts,
                        });
                        mask_span(&mut work, full.start(), full.end());
                    }
                }
            }
        }
        if start_hm.is_none() {
            let s = String::from_utf8_lossy(&work).into_owned();
            if let Some(caps) = r.time_word.captures(&s) {
                let full = caps.get(0).unwrap();
                if !overlaps_any(full.start(), full.end(), &consumed) {
                    let w = caps[1].to_lowercase();
                    let hm = match w.as_str() {
                        "noon" | "midday" => (12, 0),
                        "midnight" => (0, 0),
                        "eod" | "end of day" => (17, 0),
                        "morning" => (9, 0),
                        "afternoon" => (14, 0),
                        "evening" => (18, 0),
                        "night" => (20, 0),
                        _ => (9, 0),
                    };
                    start_hm = Some(hm);
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Time,
                        confidence: 92,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                }
            }
        }
    }

    // 11. Location ("at Third Wave Koramangala") — run AFTER time extraction so "at 3pm" is already consumed!
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.location.captures(&s) {
            let full = caps.get(0).unwrap();
            if !overlaps_any(full.start(), full.end(), &consumed) {
                let loc = caps[1].trim().to_string();
                if !loc.is_empty() {
                    location = Some(loc);
                    consumed.push((full.start(), full.end()));
                    tokens.push(TokenSpan {
                        start: full.start(),
                        end: full.end(),
                        text: full.as_str().to_string(),
                        kind: TokenKind::Location,
                        confidence: 90,
                        alternatives: vec![],
                    });
                    mask_span(&mut work, full.start(), full.end());
                }
            }
        }
    }

    // 12. Named attendees ("with Priya" / "with Priya and Elena") — keep in title for readability, extract names
    {
        let s = String::from_utf8_lossy(&work).into_owned();
        if let Some(caps) = r.attendee_with.captures(&s) {
            let names_raw = &caps[1];
            for part in names_raw.split(" and ").flat_map(|p| p.split(" & ")) {
                let p = part.trim();
                if !p.is_empty() && !attendees.iter().any(|a| a.eq_ignore_ascii_case(p)) {
                    attendees.push(p.to_string());
                }
            }
        }
    }

    // Assemble final title from original input masking ONLY accepted tokens (so dismissed spans stay in title!)
    let mut title_buf = input.as_bytes().to_vec();
    for tok in &tokens {
        let s = tok.start.min(title_buf.len());
        let e = tok.end.min(title_buf.len());
        for b in &mut title_buf[s..e] {
            *b = b' ';
        }
    }
    let raw_title = String::from_utf8_lossy(&title_buf);
    let cleaned_title = clean_title(&raw_title);
    let title = if cleaned_title.is_empty() {
        confidence = confidence.min(70);
        "Untitled Event".to_string()
    } else {
        cleaned_title
    };

    // Determine final start/end timestamps
    let final_date = parsed_date.unwrap_or(ref_date);
    let all_day = start_hm.is_none() && !is_task;

    let (start_ts, end_ts, start_epoch_ms, end_epoch_ms) = if all_day {
        let next_d = add_days(final_date, 1);
        let s_str = final_date.to_string();
        let e_str = next_d.to_string();
        let s_ms = resolve_local_datetime(final_date.at(0, 0, 0, 0), "UTC")
            .map(|z| z.timestamp().as_millisecond())
            .unwrap_or(0);
        let e_ms = resolve_local_datetime(next_d.at(0, 0, 0, 0), "UTC")
            .map(|z| z.timestamp().as_millisecond())
            .unwrap_or(s_ms + 86_400_000);
        (s_str, e_str, s_ms, e_ms)
    } else {
        let (sh, sm) = start_hm.unwrap_or((9, 0));
        let start_dt = DateTime::new(
            final_date.year(),
            final_date.month(),
            final_date.day(),
            sh,
            sm,
            0,
            0,
        )
        .unwrap_or_else(|_| final_date.at(9, 0, 0, 0));
        let start_z = resolve_local_datetime(start_dt, &target_tz)
            .unwrap_or_else(|_| resolve_local_datetime(start_dt, "UTC").unwrap());
        let end_z = if let Some((eh, em)) = end_hm {
            let mut end_date = final_date;
            if (eh, em) <= (sh, sm) {
                end_date = add_days(final_date, 1);
            }
            let end_dt = DateTime::new(
                end_date.year(),
                end_date.month(),
                end_date.day(),
                eh,
                em,
                0,
                0,
            )
            .unwrap_or_else(|_| end_date.at(10, 0, 0, 0));
            resolve_local_datetime(end_dt, &target_tz).unwrap_or_else(|_| {
                start_z
                    .checked_add(Span::new().minutes(opts.default_duration_minutes as i64))
                    .unwrap()
            })
        } else {
            let mins = duration_minutes.unwrap_or(opts.default_duration_minutes) as i64;
            start_z
                .checked_add(Span::new().minutes(mins))
                .unwrap_or_else(|_| start_z.clone())
        };
        (
            start_z.timestamp().to_string(),
            end_z.timestamp().to_string(),
            start_z.timestamp().as_millisecond(),
            end_z.timestamp().as_millisecond(),
        )
    };

    tokens.sort_by_key(|t| t.start);

    ParsedIntent {
        title,
        start_ts,
        end_ts,
        start_epoch_ms,
        end_epoch_ms,
        all_day,
        timezone: target_tz,
        rrule,
        location,
        video_provider,
        calendar_hint,
        attendees,
        remind_minutes_before,
        is_task,
        tokens,
        confidence,
    }
}

fn next_weekday_on_or_after(from: Date, target: Weekday, strict_after: bool) -> Date {
    let from_num = from.weekday().to_monday_zero_offset() as i64;
    let target_num = target.to_monday_zero_offset() as i64;
    let mut delta = (target_num - from_num).rem_euclid(7);
    if delta == 0 && strict_after {
        delta = 7;
    }
    add_days(from, delta)
}

fn resolve_single_hour(hour: i8, ap: Option<&str>) -> i8 {
    match ap {
        Some("pm") => {
            if hour < 12 {
                hour + 12
            } else {
                hour
            }
        }
        Some("am") => {
            if hour == 12 {
                0
            } else {
                hour
            }
        }
        _ => {
            // Work-hours heuristic: 1..=7 without am/pm defaults to PM (13:00..19:00)
            if (1..=7).contains(&hour) {
                hour + 12
            } else {
                hour
            }
        }
    }
}

fn resolve_hour_range(sh: i8, ap1: Option<&str>, eh: i8, ap2: Option<&str>) -> (i8, i8) {
    match (ap1, ap2) {
        (Some(a1), Some(a2)) => (
            resolve_single_hour(sh, Some(a1)),
            resolve_single_hour(eh, Some(a2)),
        ),
        (None, Some(a2)) => {
            let e = resolve_single_hour(eh, Some(a2));
            let mut s = resolve_single_hour(sh, Some(a2));
            if s > e && a2 == "pm" {
                s = resolve_single_hour(sh, Some("am"));
            }
            (s, e)
        }
        (Some(a1), None) => {
            let s = resolve_single_hour(sh, Some(a1));
            let mut e = resolve_single_hour(eh, Some(a1));
            if e <= s {
                e = (e + 12) % 24;
            }
            (s, e)
        }
        (None, None) => {
            if sh >= 13 || eh >= 13 || sh == 0 {
                (sh, eh)
            } else {
                let s = resolve_single_hour(sh, None);
                let mut e = resolve_single_hour(eh, None);
                if e <= s && eh < 12 {
                    e = eh + 12;
                }
                (s, e)
            }
        }
    }
}

fn clean_title(raw: &str) -> String {
    let mut words: Vec<&str> = raw.split_whitespace().collect();
    // Strip dangling trailing prepositions left behind after token extraction
    while let Some(&last) = words.last() {
        let l = last.to_lowercase();
        if matches!(
            l.as_str(),
            "on" | "at" | "by" | "from" | "to" | "for" | "in" | "via" | "-"
        ) {
            words.pop();
        } else {
            break;
        }
    }
    words
        .join(" ")
        .trim_matches(|c: char| c == ',' || c == '-' || c == ':')
        .trim()
        .to_string()
}

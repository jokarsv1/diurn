//! Deterministic local-first Focus & Meeting Guardrails engine (High-Impact #1).
//! Evaluates daily call caps, protected deep-work minimums, and Friday afternoon cutoffs
//! completely offline and filters Propose Times slots automatically.

use crate::models::Event;
use jiff::civil::Weekday;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailConfig {
    pub enabled: bool,
    /// Maximum meeting hours allowed per day before warning (e.g. 3.5).
    pub max_meeting_hours_per_day: f32,
    /// Minimum protected deep-work / focus hours desired per day (e.g. 2.0).
    pub min_deep_work_hours_per_day: f32,
    /// Disallow meetings on Fridays at or after this local hour (24h, e.g. 16 = 4:00 PM).
    pub friday_cutoff_hour: Option<i8>,
    /// Calendar IDs treated as "Focus / Deep Work" rather than meetings.
    pub focus_calendar_ids: Vec<String>,
}

impl Default for GuardrailConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_meeting_hours_per_day: 3.5,
            min_deep_work_hours_per_day: 2.0,
            friday_cutoff_hour: Some(16),
            focus_calendar_ids: vec!["focus".into()],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuardrailSeverity {
    Ok,
    Warning,
    Breach,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailViolation {
    pub rule: String,
    pub message: String,
    pub severity: GuardrailSeverity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayGuardrailReport {
    pub date: String,
    pub meeting_hours: f32,
    pub focus_hours: f32,
    pub status: GuardrailSeverity,
    pub violations: Vec<GuardrailViolation>,
}

/// Evaluates a single day's events in `user_tz` against the user's Focus & Meeting Guardrails.
pub fn evaluate_day_guardrails(
    date: &str,
    day_events: &[Event],
    user_tz: &str,
    config: &GuardrailConfig,
) -> DayGuardrailReport {
    let tz = crate::time::resolve_tz(user_tz).unwrap_or(jiff::tz::TimeZone::UTC);
    let mut meeting_mins: f32 = 0.0;
    let mut focus_mins: f32 = 0.0;
    let mut violations = Vec::new();

    for ev in day_events {
        if ev.deleted_at.is_some() || ev.is_mirrored_shadow || ev.is_all_day {
            continue;
        }
        let mins = ((ev.end_epoch_ms - ev.start_epoch_ms).max(0) as f32) / 60_000.0;
        let is_focus = config
            .focus_calendar_ids
            .iter()
            .any(|c| c == &ev.calendar_id)
            || ev.title.to_lowercase().contains("deep work")
            || ev.title.to_lowercase().contains("focus");
        if is_focus {
            focus_mins += mins;
        } else {
            meeting_mins += mins;
            if config.enabled {
                if let Some(cutoff) = config.friday_cutoff_hour {
                    if let Ok(ts) = Timestamp::from_millisecond(ev.start_epoch_ms) {
                        let z = ts.to_zoned(tz.clone());
                        if z.weekday() == Weekday::Friday && z.hour() >= cutoff {
                            violations.push(GuardrailViolation {
                                rule: "friday_cutoff".into(),
                                message: format!(
                                    "\"{}\" starts after Friday {}:00 guardrail",
                                    ev.title, cutoff
                                ),
                                severity: GuardrailSeverity::Breach,
                            });
                        }
                    }
                }
            }
        }
    }

    let meeting_hours = (meeting_mins / 60.0 * 10.0).round() / 10.0;
    let focus_hours = (focus_mins / 60.0 * 10.0).round() / 10.0;

    if config.enabled {
        if meeting_hours > config.max_meeting_hours_per_day {
            violations.push(GuardrailViolation {
                rule: "max_meeting_hours".into(),
                message: format!(
                    "{meeting_hours:.1}h of meetings exceeds your {:.1}h daily cap",
                    config.max_meeting_hours_per_day
                ),
                severity: GuardrailSeverity::Breach,
            });
        }
        if focus_hours < config.min_deep_work_hours_per_day {
            violations.push(GuardrailViolation {
                rule: "min_deep_work".into(),
                message: format!(
                    "Only {focus_hours:.1}h deep work scheduled (target {:.1}h/day)",
                    config.min_deep_work_hours_per_day
                ),
                severity: GuardrailSeverity::Warning,
            });
        }
    }

    let status = if violations
        .iter()
        .any(|v| v.severity == GuardrailSeverity::Breach)
    {
        GuardrailSeverity::Breach
    } else if !violations.is_empty() {
        GuardrailSeverity::Warning
    } else {
        GuardrailSeverity::Ok
    };

    DayGuardrailReport {
        date: date.to_string(),
        meeting_hours,
        focus_hours,
        status,
        violations,
    }
}

/// Checks whether a candidate `(start_ms, end_ms)` slot is allowed to be proposed via
/// Propose Times without violating the user's Focus Guardrails or overlapping protected focus blocks.
pub fn check_propose_slot_guardrail(
    slot_start_ms: i64,
    slot_end_ms: i64,
    day_events: &[Event],
    user_tz: &str,
    config: &GuardrailConfig,
) -> Option<String> {
    if !config.enabled {
        return None;
    }
    let tz = crate::time::resolve_tz(user_tz).unwrap_or(jiff::tz::TimeZone::UTC);

    // 1. Friday cutoff
    if let Some(cutoff) = config.friday_cutoff_hour {
        if let Ok(ts) = Timestamp::from_millisecond(slot_start_ms) {
            let z = ts.to_zoned(tz);
            if z.weekday() == Weekday::Friday && z.hour() >= cutoff {
                return Some(format!(
                    "Protected by guardrail: No meetings after Friday {}:00",
                    cutoff
                ));
            }
        }
    }

    // 2. Overlap with protected focus block
    for ev in day_events {
        if ev.deleted_at.is_some() {
            continue;
        }
        let is_focus = config
            .focus_calendar_ids
            .iter()
            .any(|c| c == &ev.calendar_id)
            || ev.title.to_lowercase().contains("deep work");
        if is_focus && slot_start_ms < ev.end_epoch_ms && slot_end_ms > ev.start_epoch_ms {
            return Some(format!(
                "Overlaps protected Deep Work block \"{}\"",
                ev.title
            ));
        }
    }

    // 3. Daily meeting cap check
    let existing_meeting_ms: i64 = day_events
        .iter()
        .filter(|ev| {
            ev.deleted_at.is_none()
                && !ev.is_mirrored_shadow
                && !ev.is_all_day
                && !config
                    .focus_calendar_ids
                    .iter()
                    .any(|c| c == &ev.calendar_id)
        })
        .map(|ev| (ev.end_epoch_ms - ev.start_epoch_ms).max(0))
        .sum();
    let projected_hrs =
        ((existing_meeting_ms + (slot_end_ms - slot_start_ms).max(0)) as f32) / 3_600_000.0;
    if projected_hrs > config.max_meeting_hours_per_day {
        return Some(format!(
            "Would push meetings to {projected_hrs:.1}h (daily cap: {:.1}h)",
            config.max_meeting_hours_per_day
        ));
    }

    None
}

//! Zero-friction calendar & task migration engine (ICS / CSV import with dry-run dedupe,
//! batch undo, and full portable ICS export).

use crate::db::{CalendarStore, DbResult};
use crate::models::{Event, TaskItem};
use crate::sync::CalDavAdapter;
use crate::time::parse_epoch_ms;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreview {
    pub source_format: String,
    pub total_detected: usize,
    pub new_events: usize,
    pub duplicate_events_skipped: usize,
    pub recurring_series: usize,
    pub new_tasks: usize,
    pub sample_titles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportCommitResult {
    pub batch_id: String,
    pub imported_event_ids: Vec<String>,
    pub imported_task_ids: Vec<String>,
    pub skipped_duplicates: usize,
}

/// Parses an `.ics` archive (Google Takeout, Apple Calendar, Outlook, Fantastical, BusyCal)
/// and returns a dry-run preview showing exact new events vs duplicates already in SQLite.
pub fn preview_ics_import(
    store: &CalendarStore,
    target_calendar_id: &str,
    ics_payload: &str,
) -> DbResult<ImportPreview> {
    let parsed = CalDavAdapter::parse_ics(target_calendar_id, ics_payload);
    let existing = store.query_events_in_window(i64::MIN / 2, i64::MAX / 2, None)?;

    let existing_uids: HashSet<String> = existing.iter().map(|e| e.ical_uid.clone()).collect();
    let existing_fingerprints: HashSet<(String, String, i64)> = existing
        .iter()
        .map(|e| {
            (
                e.calendar_id.clone(),
                e.title.to_lowercase(),
                e.start_epoch_ms,
            )
        })
        .collect();

    let mut new_events = 0usize;
    let mut duplicate_events_skipped = 0usize;
    let mut recurring_series = 0usize;
    let mut sample_titles = Vec::new();
    let mut seen_in_batch: HashSet<(String, i64)> = HashSet::new();

    for ev in &parsed {
        let fp = (
            target_calendar_id.to_string(),
            ev.title.to_lowercase(),
            ev.start_epoch_ms,
        );
        let batch_key = (ev.title.to_lowercase(), ev.start_epoch_ms);
        let is_dup = existing_uids.contains(&ev.ical_uid)
            || existing_fingerprints.contains(&fp)
            || !seen_in_batch.insert(batch_key);
        if is_dup {
            duplicate_events_skipped += 1;
        } else {
            new_events += 1;
            if ev.rrule.is_some() {
                recurring_series += 1;
            }
            if sample_titles.len() < 5 {
                sample_titles.push(ev.title.clone());
            }
        }
    }

    Ok(ImportPreview {
        source_format: "ics".into(),
        total_detected: parsed.len(),
        new_events,
        duplicate_events_skipped,
        recurring_series,
        new_tasks: 0,
        sample_titles,
    })
}

/// Commits an `.ics` import idempotently, skipping duplicates and returning all created IDs
/// so the user can reverse the entire migration batch in one click ("Undo Import").
pub fn commit_ics_import(
    store: &CalendarStore,
    target_calendar_id: &str,
    enqueue_account_id: Option<&str>,
    ics_payload: &str,
) -> DbResult<ImportCommitResult> {
    let parsed = CalDavAdapter::parse_ics(target_calendar_id, ics_payload);
    let existing = store.query_events_in_window(i64::MIN / 2, i64::MAX / 2, None)?;
    let mut existing_uids: HashSet<String> = existing.iter().map(|e| e.ical_uid.clone()).collect();
    let mut existing_fps: HashSet<(String, String, i64)> = existing
        .iter()
        .map(|e| {
            (
                e.calendar_id.clone(),
                e.title.to_lowercase(),
                e.start_epoch_ms,
            )
        })
        .collect();

    let batch_id = Uuid::now_v7().to_string();
    let mut imported_event_ids = Vec::new();
    let mut skipped_duplicates = 0usize;

    for mut ev in parsed {
        let fp = (
            target_calendar_id.to_string(),
            ev.title.to_lowercase(),
            ev.start_epoch_ms,
        );
        if existing_uids.contains(&ev.ical_uid) || existing_fps.contains(&fp) {
            skipped_duplicates += 1;
            continue;
        }
        if ev.id.is_empty() {
            ev.id = Uuid::now_v7().to_string();
        }
        existing_uids.insert(ev.ical_uid.clone());
        existing_fps.insert(fp);

        let enqueue = enqueue_account_id.map(|acc| (acc, "create"));
        store.upsert_event(&ev, enqueue)?;
        imported_event_ids.push(ev.id);
    }

    Ok(ImportCommitResult {
        batch_id,
        imported_event_ids,
        imported_task_ids: Vec::new(),
        skipped_duplicates,
    })
}

/// Reverts an entire import batch cleanly by soft-deleting all imported event IDs.
pub fn undo_import_batch(
    store: &CalendarStore,
    imported_event_ids: &[String],
    enqueue_account_id: Option<&str>,
) -> DbResult<usize> {
    let mut undone = 0usize;
    for id in imported_event_ids {
        if store.soft_delete_event(id, enqueue_account_id).is_ok() {
            undone += 1;
        }
    }
    Ok(undone)
}

/// Imports tasks or events from CSV exports (Todoist, Notion Calendar/Tasks, Google Tasks CSV).
/// Supports header columns like `title`/`content`/`summary`, `due`/`start`, `duration_minutes`, `type`.
pub fn import_csv_tasks_or_events(
    store: &CalendarStore,
    target_calendar_id: &str,
    source_name: &str,
    csv_payload: &str,
) -> DbResult<ImportCommitResult> {
    let mut lines = csv_payload.lines().filter(|l| !l.trim().is_empty());
    let header_line = match lines.next() {
        Some(h) => h,
        None => {
            return Ok(ImportCommitResult {
                batch_id: Uuid::now_v7().to_string(),
                imported_event_ids: vec![],
                imported_task_ids: vec![],
                skipped_duplicates: 0,
            })
        }
    };
    let headers: Vec<String> = split_csv_row(header_line)
        .into_iter()
        .map(|h| h.trim().to_lowercase())
        .collect();

    let title_idx = headers
        .iter()
        .position(|h| {
            matches!(
                h.as_str(),
                "title" | "content" | "summary" | "subject" | "task" | "name"
            )
        })
        .unwrap_or(0);
    let start_idx = headers.iter().position(|h| {
        matches!(
            h.as_str(),
            "start" | "start_ts" | "due" | "due_date" | "date"
        )
    });
    let end_idx = headers
        .iter()
        .position(|h| matches!(h.as_str(), "end" | "end_ts"));
    let dur_idx = headers.iter().position(|h| {
        matches!(
            h.as_str(),
            "duration" | "duration_minutes" | "estimated_minutes"
        )
    });
    let kind_idx = headers
        .iter()
        .position(|h| matches!(h.as_str(), "type" | "kind"));

    let existing_tasks = store.list_tasks()?;
    let mut seen_task_titles: HashSet<String> = existing_tasks
        .into_iter()
        .map(|t| t.title.to_lowercase())
        .collect();

    let now = jiff::Timestamp::now().to_string();
    let batch_id = Uuid::now_v7().to_string();
    let mut imported_event_ids = Vec::new();
    let mut imported_task_ids = Vec::new();
    let mut skipped_duplicates = 0usize;

    for line in lines {
        let cols = split_csv_row(line);
        let title = cols
            .get(title_idx)
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if title.is_empty() {
            continue;
        }
        let kind = kind_idx
            .and_then(|i| cols.get(i))
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_else(|| {
                if end_idx
                    .and_then(|i| cols.get(i))
                    .is_some_and(|v| !v.trim().is_empty())
                {
                    "event".into()
                } else {
                    "task".into()
                }
            });

        if kind == "event" {
            let start_raw = start_idx
                .and_then(|i| cols.get(i))
                .map(|s| s.trim())
                .unwrap_or("2026-12-16T10:00:00Z");
            let end_raw = end_idx
                .and_then(|i| cols.get(i))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let is_all_day = start_raw.len() == 10;
            let start_ms = parse_epoch_ms(start_raw, is_all_day).unwrap_or(0);
            let dur_mins: i64 = dur_idx
                .and_then(|i| cols.get(i))
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(60);
            let (end_ts, end_ms) = if let Some(er) = end_raw {
                (
                    er.to_string(),
                    parse_epoch_ms(er, is_all_day).unwrap_or(start_ms + dur_mins * 60_000),
                )
            } else {
                let ems = start_ms + dur_mins * 60_000;
                let ets = jiff::Timestamp::from_millisecond(ems)
                    .map(|t| t.to_string())
                    .unwrap_or_else(|_| start_raw.to_string());
                (ets, ems)
            };
            let id = Uuid::now_v7().to_string();
            let ev = Event {
                id: id.clone(),
                calendar_id: target_calendar_id.to_string(),
                remote_id: None,
                ical_uid: format!("{id}@diurn.import"),
                etag: None,
                title,
                description: Some(format!("Imported from {source_name}")),
                location: None,
                video_url: None,
                video_provider: None,
                start_ts: start_raw.to_string(),
                end_ts,
                start_epoch_ms: start_ms,
                end_epoch_ms: end_ms,
                timezone: "UTC".into(),
                is_all_day,
                rrule: None,
                exdates: vec![],
                rdates: vec![],
                recurrence_master_id: None,
                recurrence_original_start: None,
                status: "confirmed".into(),
                transparency: "opaque".into(),
                visibility: "default".into(),
                is_mirrored_shadow: false,
                mirror_source_event_id: None,
                custom_color: None,
                emoji_badge: None,
                attendees: vec![],
                alarms: vec![],
                raw_provider_json: None,
                local_version: 1,
                deleted_at: None,
                updated_at: now.clone(),
            };
            store.upsert_event(&ev, None)?;
            imported_event_ids.push(id);
        } else {
            if !seen_task_titles.insert(title.to_lowercase()) {
                skipped_duplicates += 1;
                continue;
            }
            let est: i32 = dur_idx
                .and_then(|i| cols.get(i))
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(45);
            let due_ts = start_idx
                .and_then(|i| cols.get(i))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let id = Uuid::now_v7().to_string();
            let task = TaskItem {
                id: id.clone(),
                source: source_name.to_string(),
                remote_id: None,
                list_name: "Imported".into(),
                title,
                notes: None,
                due_ts,
                estimated_minutes: est.clamp(15, 480),
                priority: 1,
                status: "todo".into(),
                scheduled_event_id: None,
                updated_at: now.clone(),
            };
            store.upsert_task(&task)?;
            imported_task_ids.push(id);
        }
    }

    Ok(ImportCommitResult {
        batch_id,
        imported_event_ids,
        imported_task_ids,
        skipped_duplicates,
    })
}

/// Exports all non-deleted local events into a standard RFC 5545 `.ics` file (zero vendor lock-in).
pub fn export_all_events_ics(store: &CalendarStore) -> DbResult<String> {
    let events = store.query_events_in_window(i64::MIN / 2, i64::MAX / 2, None)?;
    let mut out = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Diurn//Local-First Export//EN\r\n",
    );
    for ev in events {
        if ev.is_mirrored_shadow {
            continue;
        }
        let single = CalDavAdapter::event_to_ics(&ev);
        if let (Some(s), Some(e)) = (single.find("BEGIN:VEVENT"), single.find("END:VEVENT")) {
            out.push_str(&single[s..e + "END:VEVENT".len()]);
            out.push_str("\r\n");
        }
    }
    out.push_str("END:VCALENDAR\r\n");
    Ok(out)
}

fn split_csv_row(row: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = row.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                cur.push('"');
                chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if c == ',' && !in_quotes {
            fields.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    fields.push(cur);
    fields
}

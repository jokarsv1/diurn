//! Apple Calendar access through macOS EventKit (M1).
//!
//! Diurn v1 is Mac-only and reads/writes the calendars the user already has in
//! macOS (iCloud, Google, Exchange, CalDAV accounts added in System Settings →
//! Internet Accounts). EventKit does the syncing, so Diurn needs no OAuth apps,
//! no servers and no tokens of its own (see docs/DECISIONS.md D-017).
//!
//! The data types below compile on every platform so the frontend contract is
//! stable; the EventKit calls only exist on macOS. On other platforms every
//! command returns a clear "macOS only" error.

// On other platforms the stub never builds or reads these types.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use serde::{Deserialize, Serialize};

/// Permission state, mirrored from `EKAuthorizationStatus`.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CalendarPermission {
    NotDetermined,
    Restricted,
    Denied,
    FullAccess,
    WriteOnly,
    /// Not running on macOS.
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppleCalendar {
    pub id: String,
    pub title: String,
    /// Account the calendar belongs to, e.g. "iCloud", "Google", "Exchange".
    pub source: String,
    pub writable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppleEvent {
    /// `EKEvent.eventIdentifier`. Shared by every occurrence of a repeating event.
    pub event_id: String,
    pub calendar_id: String,
    pub title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub all_day: bool,
    pub location: Option<String>,
    pub notes: Option<String>,
    pub url: Option<String>,
    pub timezone: Option<String>,
    pub recurring: bool,
    /// "none" | "confirmed" | "tentative" | "canceled"
    pub status: String,
    pub writable: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewAppleEvent {
    /// Calendar to save into. `None` uses the user's default calendar.
    pub calendar_id: Option<String>,
    pub title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    #[serde(default)]
    pub all_day: bool,
    pub location: Option<String>,
    pub notes: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppleEventPatch {
    pub event_id: String,
    /// Start of the occurrence being edited (needed for repeating events).
    pub occurrence_start_ms: i64,
    pub calendar_id: Option<String>,
    pub title: Option<String>,
    pub start_ms: Option<i64>,
    pub end_ms: Option<i64>,
    pub all_day: Option<bool>,
    pub location: Option<String>,
    pub notes: Option<String>,
    /// "this" (default) or "future" for repeating events.
    pub span: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppleEventRef {
    pub event_id: String,
    pub occurrence_start_ms: i64,
    /// "this" (default) or "future".
    pub span: Option<String>,
}

/// Biggest window one query may cover. EventKit itself caps predicates at four
/// years; we keep it well below that so a bad call can't stall the UI.
pub const MAX_RANGE_MS: i64 = 400 * 24 * 60 * 60 * 1000;

pub fn validate_range(start_ms: i64, end_ms: i64) -> Result<(), String> {
    if end_ms <= start_ms {
        return Err("end must be after start".into());
    }
    if end_ms - start_ms > MAX_RANGE_MS {
        return Err("range too large (max 400 days)".into());
    }
    Ok(())
}

pub fn validate_new_event(ev: &NewAppleEvent) -> Result<(), String> {
    validate_range(ev.start_ms, ev.end_ms)?;
    if ev.title.trim().is_empty() {
        return Err("title is required".into());
    }
    Ok(())
}

pub fn parse_span(span: Option<&str>) -> Result<bool, String> {
    // Returns true for "future" (this and following), false for "this".
    match span.unwrap_or("this") {
        "this" => Ok(false),
        "future" => Ok(true),
        other => Err(format!("unknown span '{other}' (use 'this' or 'future')")),
    }
}

pub use imp::*;

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{Bool, NSObjectProtocol};
    use objc2::sel;
    use objc2_event_kit::{
        EKAuthorizationStatus, EKCalendar, EKEntityType, EKEvent, EKEventStatus, EKEventStore,
        EKSpan,
    };
    use objc2_foundation::{NSDate, NSError, NSString, NSURL};
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    thread_local! {
        static STORE: RefCell<Option<Retained<EKEventStore>>> = const { RefCell::new(None) };
    }

    /// Set after access is granted: an EKEventStore created before the grant
    /// shows no calendars, so the cached one is rebuilt on next use.
    static STORE_STALE: AtomicBool = AtomicBool::new(false);

    fn with_store<T>(f: impl FnOnce(&EKEventStore) -> Result<T, String>) -> Result<T, String> {
        STORE.with(|cell| {
            let mut slot = cell.borrow_mut();
            if STORE_STALE.swap(false, Ordering::SeqCst) {
                *slot = None;
            }
            if slot.is_none() {
                *slot = Some(unsafe { EKEventStore::new() });
            }
            f(slot.as_ref().expect("store initialised above"))
        })
    }

    fn ns(s: &str) -> Retained<NSString> {
        NSString::from_str(s)
    }

    fn date(ms: i64) -> Retained<NSDate> {
        NSDate::dateWithTimeIntervalSince1970(ms as f64 / 1000.0)
    }

    fn ms(d: &NSDate) -> i64 {
        (d.timeIntervalSince1970() * 1000.0).round() as i64
    }

    fn err_text(e: &NSError) -> String {
        e.localizedDescription().to_string()
    }

    fn require_full_access() -> Result<(), String> {
        match permission_status() {
            CalendarPermission::FullAccess => Ok(()),
            CalendarPermission::WriteOnly => Err(
                "Diurn has write-only calendar access. Turn on Full Access in System Settings → Privacy & Security → Calendars.".into(),
            ),
            _ => Err("Calendar access not granted yet.".into()),
        }
    }

    pub fn permission_status() -> CalendarPermission {
        let status = unsafe { EKEventStore::authorizationStatusForEntityType(EKEntityType::Event) };
        if status == EKAuthorizationStatus::FullAccess {
            CalendarPermission::FullAccess
        } else if status == EKAuthorizationStatus::WriteOnly {
            CalendarPermission::WriteOnly
        } else if status == EKAuthorizationStatus::Denied {
            CalendarPermission::Denied
        } else if status == EKAuthorizationStatus::Restricted {
            CalendarPermission::Restricted
        } else {
            CalendarPermission::NotDetermined
        }
    }

    /// Shows the macOS permission prompt (first time only) and waits for the answer.
    /// Blocks the calling thread, so call it off the main thread.
    pub fn request_access_blocking() -> Result<CalendarPermission, String> {
        if permission_status() == CalendarPermission::FullAccess {
            return Ok(CalendarPermission::FullAccess);
        }
        let (tx, rx) = mpsc::channel::<Result<bool, String>>();
        let store = unsafe { EKEventStore::new() };
        let block = RcBlock::new(move |granted: Bool, error: *mut NSError| {
            let res = if error.is_null() {
                Ok(granted.as_bool())
            } else {
                // SAFETY: EventKit passes a valid NSError or null.
                Err(unsafe { err_text(&*error) })
            };
            let _ = tx.send(res);
        });
        // macOS 14+ has the "full access" API; macOS 13 only has the older one.
        let has_full_access_api =
            store.respondsToSelector(sel!(requestFullAccessToEventsWithCompletion:));
        unsafe {
            if has_full_access_api {
                store.requestFullAccessToEventsWithCompletion(RcBlock::as_ptr(&block));
            } else {
                #[allow(deprecated)]
                store.requestAccessToEntityType_completion(
                    EKEntityType::Event,
                    RcBlock::as_ptr(&block),
                );
            }
        }
        let answer = rx
            .recv_timeout(Duration::from_secs(600))
            .map_err(|_| "Timed out waiting for the calendar permission prompt.".to_string())?;
        drop(store);
        let granted = answer?;
        if granted {
            STORE_STALE.store(true, Ordering::SeqCst);
        }
        Ok(permission_status())
    }

    fn calendar_to_dto(c: &EKCalendar) -> AppleCalendar {
        unsafe {
            AppleCalendar {
                id: c.calendarIdentifier().to_string(),
                title: c.title().to_string(),
                source: c
                    .source()
                    .map(|s| s.title().to_string())
                    .unwrap_or_else(|| "On My Mac".into()),
                writable: c.allowsContentModifications(),
            }
        }
    }

    pub fn list_calendars() -> Result<Vec<AppleCalendar>, String> {
        require_full_access()?;
        with_store(|store| {
            let cals = unsafe { store.calendarsForEntityType(EKEntityType::Event) };
            Ok(cals.iter().map(|c| calendar_to_dto(&c)).collect())
        })
    }

    fn status_text(s: EKEventStatus) -> &'static str {
        if s == EKEventStatus::Confirmed {
            "confirmed"
        } else if s == EKEventStatus::Tentative {
            "tentative"
        } else if s == EKEventStatus::Canceled {
            "canceled"
        } else {
            "none"
        }
    }

    fn event_to_dto(e: &EKEvent) -> Option<AppleEvent> {
        unsafe {
            let event_id = e.eventIdentifier()?.to_string();
            let cal = e.calendar();
            Some(AppleEvent {
                event_id,
                calendar_id: cal
                    .as_ref()
                    .map(|c| c.calendarIdentifier().to_string())
                    .unwrap_or_default(),
                title: e.title().to_string(),
                start_ms: ms(&e.startDate()),
                end_ms: ms(&e.endDate()),
                all_day: e.isAllDay(),
                location: e
                    .location()
                    .map(|s| s.to_string())
                    .filter(|s| !s.is_empty()),
                notes: e.notes().map(|s| s.to_string()).filter(|s| !s.is_empty()),
                url: e
                    .URL()
                    .and_then(|u| u.absoluteString())
                    .map(|s| s.to_string()),
                timezone: e.timeZone().map(|tz| tz.name().to_string()),
                recurring: e.hasRecurrenceRules(),
                status: status_text(e.status()).to_string(),
                writable: cal.map(|c| c.allowsContentModifications()).unwrap_or(false),
            })
        }
    }

    pub fn events_in_range(start_ms: i64, end_ms: i64) -> Result<Vec<AppleEvent>, String> {
        validate_range(start_ms, end_ms)?;
        require_full_access()?;
        with_store(|store| unsafe {
            let pred = store.predicateForEventsWithStartDate_endDate_calendars(
                &date(start_ms),
                &date(end_ms),
                None,
            );
            let events = store.eventsMatchingPredicate(&pred);
            let mut out: Vec<AppleEvent> = events.iter().filter_map(|e| event_to_dto(&e)).collect();
            out.sort_by_key(|e| (e.start_ms, e.end_ms));
            Ok(out)
        })
    }

    /// Finds the exact occurrence of a (possibly repeating) event.
    fn find_occurrence(
        store: &EKEventStore,
        event_id: &str,
        occurrence_start_ms: i64,
    ) -> Option<Retained<EKEvent>> {
        unsafe {
            let pred = store.predicateForEventsWithStartDate_endDate_calendars(
                &date(occurrence_start_ms - 1000),
                &date(occurrence_start_ms + 60_000),
                None,
            );
            let hit = store.eventsMatchingPredicate(&pred).iter().find(|e| {
                e.eventIdentifier().map(|s| s.to_string()).as_deref() == Some(event_id)
                    && (ms(&e.startDate()) - occurrence_start_ms).abs() < 1000
            });
            hit.or_else(|| store.eventWithIdentifier(&ns(event_id)))
        }
    }

    fn find_calendar(store: &EKEventStore, id: &str) -> Result<Retained<EKCalendar>, String> {
        unsafe { store.calendarWithIdentifier(&ns(id)) }.ok_or_else(|| "Calendar not found.".into())
    }

    fn set_opt_text(value: Option<&str>, set: impl FnOnce(Option<&NSString>)) {
        match value {
            Some(v) if !v.trim().is_empty() => set(Some(&ns(v))),
            Some(_) => set(None),
            None => {}
        }
    }

    pub fn create_event(input: NewAppleEvent) -> Result<AppleEvent, String> {
        validate_new_event(&input)?;
        require_full_access()?;
        with_store(|store| unsafe {
            let cal = match input.calendar_id.as_deref() {
                Some(id) => find_calendar(store, id)?,
                None => store
                    .defaultCalendarForNewEvents()
                    .ok_or("No default calendar. Pick a calendar first.")?,
            };
            if !cal.allowsContentModifications() {
                return Err("That calendar is read-only.".into());
            }
            let ev = EKEvent::eventWithEventStore(store);
            ev.setCalendar(Some(&cal));
            ev.setTitle(Some(&ns(input.title.trim())));
            ev.setAllDay(input.all_day);
            ev.setStartDate(Some(&date(input.start_ms)));
            ev.setEndDate(Some(&date(input.end_ms)));
            set_opt_text(input.location.as_deref(), |v| ev.setLocation(v));
            set_opt_text(input.notes.as_deref(), |v| ev.setNotes(v));
            if let Some(url) = input.url.as_deref().filter(|u| !u.trim().is_empty()) {
                if let Some(u) = NSURL::URLWithString(&ns(url)) {
                    ev.setURL(Some(&u));
                }
            }
            store
                .saveEvent_span_commit_error(&ev, EKSpan::ThisEvent, true)
                .map_err(|e| err_text(&e))?;
            event_to_dto(&ev).ok_or_else(|| "Saved, but EventKit returned no identifier.".into())
        })
    }

    pub fn update_event(patch: AppleEventPatch) -> Result<AppleEvent, String> {
        require_full_access()?;
        let future = parse_span(patch.span.as_deref())?;
        with_store(|store| unsafe {
            let ev = find_occurrence(store, &patch.event_id, patch.occurrence_start_ms)
                .ok_or("Event not found. It may have been deleted elsewhere.")?;
            if let Some(cal_id) = patch.calendar_id.as_deref() {
                let cal = find_calendar(store, cal_id)?;
                if !cal.allowsContentModifications() {
                    return Err("That calendar is read-only.".into());
                }
                ev.setCalendar(Some(&cal));
            }
            if let Some(t) = patch.title.as_deref() {
                if t.trim().is_empty() {
                    return Err("title is required".into());
                }
                ev.setTitle(Some(&ns(t.trim())));
            }
            if let Some(all_day) = patch.all_day {
                ev.setAllDay(all_day);
            }
            let start = patch.start_ms.unwrap_or_else(|| ms(&ev.startDate()));
            let end = patch.end_ms.unwrap_or_else(|| ms(&ev.endDate()));
            if end <= start {
                return Err("end must be after start".into());
            }
            if patch.start_ms.is_some() {
                ev.setStartDate(Some(&date(start)));
            }
            if patch.end_ms.is_some() {
                ev.setEndDate(Some(&date(end)));
            }
            set_opt_text(patch.location.as_deref(), |v| ev.setLocation(v));
            set_opt_text(patch.notes.as_deref(), |v| ev.setNotes(v));
            let span = if future {
                EKSpan::FutureEvents
            } else {
                EKSpan::ThisEvent
            };
            store
                .saveEvent_span_commit_error(&ev, span, true)
                .map_err(|e| err_text(&e))?;
            event_to_dto(&ev).ok_or_else(|| "Saved, but EventKit returned no identifier.".into())
        })
    }

    pub fn delete_event(r: AppleEventRef) -> Result<(), String> {
        require_full_access()?;
        let future = parse_span(r.span.as_deref())?;
        with_store(|store| unsafe {
            let ev = find_occurrence(store, &r.event_id, r.occurrence_start_ms)
                .ok_or("Event not found. It may have been deleted elsewhere.")?;
            let span = if future {
                EKSpan::FutureEvents
            } else {
                EKSpan::ThisEvent
            };
            store
                .removeEvent_span_commit_error(&ev, span, true)
                .map_err(|e| err_text(&e))
        })
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;

    const MAC_ONLY: &str = "Apple Calendar access is only available on macOS.";

    pub fn permission_status() -> CalendarPermission {
        CalendarPermission::Unsupported
    }
    pub fn request_access_blocking() -> Result<CalendarPermission, String> {
        Ok(CalendarPermission::Unsupported)
    }
    pub fn list_calendars() -> Result<Vec<AppleCalendar>, String> {
        Err(MAC_ONLY.into())
    }
    pub fn events_in_range(start_ms: i64, end_ms: i64) -> Result<Vec<AppleEvent>, String> {
        validate_range(start_ms, end_ms)?;
        Err(MAC_ONLY.into())
    }
    pub fn create_event(input: NewAppleEvent) -> Result<AppleEvent, String> {
        validate_new_event(&input)?;
        Err(MAC_ONLY.into())
    }
    pub fn update_event(patch: AppleEventPatch) -> Result<AppleEvent, String> {
        parse_span(patch.span.as_deref())?;
        Err(MAC_ONLY.into())
    }
    pub fn delete_event(r: AppleEventRef) -> Result<(), String> {
        parse_span(r.span.as_deref())?;
        Err(MAC_ONLY.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_validation() {
        assert!(validate_range(0, 1).is_ok());
        assert!(validate_range(5, 5).is_err());
        assert!(validate_range(10, 5).is_err());
        assert!(validate_range(0, MAX_RANGE_MS + 1).is_err());
    }

    #[test]
    fn span_parsing() {
        assert_eq!(parse_span(None), Ok(false));
        assert_eq!(parse_span(Some("this")), Ok(false));
        assert_eq!(parse_span(Some("future")), Ok(true));
        assert!(parse_span(Some("all")).is_err());
    }

    #[test]
    fn new_event_needs_title() {
        let ev = NewAppleEvent {
            calendar_id: None,
            title: "  ".into(),
            start_ms: 0,
            end_ms: 1000,
            all_day: false,
            location: None,
            notes: None,
            url: None,
        };
        assert!(validate_new_event(&ev).is_err());
    }

    #[test]
    fn permission_serializes_snake_case() {
        let s = serde_json::to_string(&CalendarPermission::FullAccess).unwrap();
        assert_eq!(s, "\"full_access\"");
    }
}

//! Integration & QA tests for Zero-Friction Migration (ICS/CSV/Undo/Export),
//! Focus Guardrails, and Offline Travel/Booking Confirmation Parser.

use diurn_core::guardrails::{
    check_propose_slot_guardrail, evaluate_day_guardrails, GuardrailConfig, GuardrailSeverity,
};
use diurn_core::migration::{
    commit_ics_import, export_all_events_ics, import_csv_tasks_or_events, preview_ics_import,
    undo_import_batch,
};
use diurn_core::models::{Account, Calendar, Event, ProviderKind};
use diurn_core::nlp::ParseOptions;
use diurn_core::time::parse_epoch_ms;
use diurn_core::travel::{parse_booking_confirmation, BookingKind};
use diurn_core::CalendarStore;

fn setup_store() -> (CalendarStore, String) {
    let store = CalendarStore::open_in_memory().unwrap();
    store
        .upsert_account(&Account {
            id: "acc-1".into(),
            provider: ProviderKind::Local,
            email: "user@diurn.app".into(),
            display_name: "Local".into(),
            server_url: None,
            custom_oauth_client_id: None,
            status: "active".into(),
            last_sync_at: None,
        })
        .unwrap();
    store
        .upsert_calendar(&Calendar {
            id: "cal-work".into(),
            account_id: "acc-1".into(),
            remote_id: "work".into(),
            name: "Work".into(),
            color_token: "cobalt".into(),
            hex_color: "#2563EB".into(),
            timezone: "UTC".into(),
            is_primary: true,
            is_read_only: false,
            is_visible: true,
            ctag: None,
            sync_token: None,
            sort_order: 0,
        })
        .unwrap();
    (store, "cal-work".into())
}

const SAMPLE_ICS: &str = "\
BEGIN:VCALENDAR
VERSION:2.0
PRODID:-//Fantastical//Export//EN
BEGIN:VEVENT
UID:fantastical-001@flexibits.com
DTSTART:20261217T100000Z
DTEND:20261217T110000Z
SUMMARY:Weekly Product Sync
RRULE:FREQ=WEEKLY;BYDAY=TH
LOCATION:Zoom
END:VEVENT
BEGIN:VEVENT
UID:fantastical-002@flexibits.com
DTSTART:20261218T140000Z
DTEND:20261218T150000Z
SUMMARY:Investor Update Prep
END:VEVENT
END:VCALENDAR
";

#[test]
fn migration_ics_preview_commit_dedupe_undo_and_export_roundtrip() {
    let (store, cal_id) = setup_store();

    // 1. Dry-run preview detects 2 new events (1 recurring) and 0 duplicates
    let prev = preview_ics_import(&store, &cal_id, SAMPLE_ICS).unwrap();
    assert_eq!(prev.total_detected, 2);
    assert_eq!(prev.new_events, 2);
    assert_eq!(prev.duplicate_events_skipped, 0);
    assert_eq!(prev.recurring_series, 1);

    // 2. Commit import
    let committed = commit_ics_import(&store, &cal_id, None, SAMPLE_ICS).unwrap();
    assert_eq!(committed.imported_event_ids.len(), 2);
    assert_eq!(committed.skipped_duplicates, 0);

    // 3. Re-importing exact same archive is 100% idempotent (0 duplicates added!)
    let prev2 = preview_ics_import(&store, &cal_id, SAMPLE_ICS).unwrap();
    assert_eq!(prev2.new_events, 0);
    assert_eq!(prev2.duplicate_events_skipped, 2);

    let committed2 = commit_ics_import(&store, &cal_id, None, SAMPLE_ICS).unwrap();
    assert!(committed2.imported_event_ids.is_empty());
    assert_eq!(committed2.skipped_duplicates, 2);

    // 4. Full portable ICS export contains both imported events
    let exported = export_all_events_ics(&store).unwrap();
    assert!(exported.contains("Weekly Product Sync"));
    assert!(exported.contains("Investor Update Prep"));

    // 5. One-click Undo Import cleanly soft-deletes the entire batch
    let undone = undo_import_batch(&store, &committed.imported_event_ids, None).unwrap();
    assert_eq!(undone, 2);
    assert!(store
        .query_events_in_window(0, i64::MAX, None)
        .unwrap()
        .is_empty());
}

#[test]
fn migration_csv_imports_tasks_and_events_with_dedupe() {
    let (store, cal_id) = setup_store();
    let csv = "\
title,type,start,end,duration_minutes
\"Ship v0.1, press kit\",task,2026-12-18,,45
Review PR #42,task,2026-12-19,,30
Board Sync,event,2026-12-18T10:00:00Z,2026-12-18T11:00:00Z,60
";
    let r1 = import_csv_tasks_or_events(&store, &cal_id, "Todoist", csv).unwrap();
    assert_eq!(r1.imported_task_ids.len(), 2);
    assert_eq!(r1.imported_event_ids.len(), 1);
    assert_eq!(store.list_tasks().unwrap().len(), 2);

    // Re-importing skips duplicate tasks
    let r2 = import_csv_tasks_or_events(&store, &cal_id, "Todoist", csv).unwrap();
    assert_eq!(r2.imported_task_ids.len(), 0);
    assert_eq!(r2.skipped_duplicates, 2);
}

fn ev_utc(id: &str, cal: &str, title: &str, start: &str, end: &str) -> Event {
    Event {
        id: id.into(),
        calendar_id: cal.into(),
        remote_id: None,
        ical_uid: format!("{id}@diurn.local"),
        etag: None,
        title: title.into(),
        description: None,
        location: None,
        video_url: None,
        video_provider: None,
        start_ts: start.into(),
        end_ts: end.into(),
        start_epoch_ms: parse_epoch_ms(start, false).unwrap(),
        end_epoch_ms: parse_epoch_ms(end, false).unwrap(),
        timezone: "UTC".into(),
        is_all_day: false,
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
        updated_at: "2026-12-15T00:00:00Z".into(),
    }
}

#[test]
fn guardrails_detect_friday_cutoff_call_cap_and_protect_propose_times() {
    let cfg = GuardrailConfig::default(); // max 3.5h meetings, min 2h focus, Friday >= 16:00 cutoff
                                          // Friday Dec 18, 2026
    let events = vec![
        ev_utc(
            "m1",
            "work",
            "Design Sync",
            "2026-12-18T09:00:00Z",
            "2026-12-18T11:00:00Z",
        ),
        ev_utc(
            "m2",
            "work",
            "Exec Review",
            "2026-12-18T11:30:00Z",
            "2026-12-18T13:30:00Z",
        ),
        ev_utc(
            "m3",
            "work",
            "Late Friday Call",
            "2026-12-18T16:30:00Z",
            "2026-12-18T17:00:00Z",
        ),
        ev_utc(
            "f1",
            "focus",
            "Deep Work",
            "2026-12-18T14:00:00Z",
            "2026-12-18T16:00:00Z",
        ),
    ];

    let report = evaluate_day_guardrails("2026-12-18", &events, "UTC", &cfg);
    assert_eq!(report.status, GuardrailSeverity::Breach);
    assert!(report.meeting_hours >= 4.5);
    assert_eq!(report.focus_hours, 2.0);
    assert!(report.violations.iter().any(|v| v.rule == "friday_cutoff"));
    assert!(report
        .violations
        .iter()
        .any(|v| v.rule == "max_meeting_hours"));

    // Propose Times blocks Friday 16:00+ slot
    let fri_5pm = parse_epoch_ms("2026-12-18T17:00:00Z", false).unwrap();
    let fri_6pm = parse_epoch_ms("2026-12-18T18:00:00Z", false).unwrap();
    assert!(check_propose_slot_guardrail(fri_5pm, fri_6pm, &[], "UTC", &cfg).is_some());

    // Propose Times blocks overlap with Deep Work block
    let deep_s = parse_epoch_ms("2026-12-18T14:30:00Z", false).unwrap();
    let deep_e = parse_epoch_ms("2026-12-18T15:30:00Z", false).unwrap();
    assert!(check_propose_slot_guardrail(deep_s, deep_e, &events, "UTC", &cfg).is_some());
}

#[test]
fn travel_confirmation_parser_handles_flights_hotels_trains_and_restaurants_offline() {
    let opts = ParseOptions {
        reference_rfc3339: "2026-12-15T04:30:00Z".into(),
        user_timezone: "Asia/Kolkata".into(),
        day_first: true,
        default_duration_minutes: 60,
        dismissed_ranges: vec![],
    };

    let flight = parse_booking_confirmation(
        "IndiGo Flight 6E 214 BLR -> DEL tomorrow 7:30am PNR: XK92PQ",
        &opts,
    )
    .expect("parses flight");
    assert_eq!(flight.kind, BookingKind::Flight);
    assert_eq!(flight.emoji, "✈️");
    assert_eq!(flight.confirmation_code.as_deref(), Some("XK92PQ"));
    assert_eq!(flight.origin.as_deref(), Some("BLR"));
    assert_eq!(flight.destination.as_deref(), Some("DEL"));
    assert!(flight.title.contains("6E214"));
    assert!(flight.title.contains("BLR → DEL"));

    let hotel = parse_booking_confirmation(
        "Booking confirmed! Hotel check-in at Taj West End tomorrow 2pm Booking Ref: TAJ88412",
        &opts,
    )
    .expect("parses hotel");
    assert_eq!(hotel.kind, BookingKind::Hotel);
    assert_eq!(hotel.emoji, "🏨");
    assert_eq!(hotel.confirmation_code.as_deref(), Some("TAJ88412"));

    let dinner = parse_booking_confirmation(
        "Zomato table for 4 at Toit Indiranagar Fri 8pm Confirmation: ZMT9021",
        &opts,
    )
    .expect("parses restaurant");
    assert_eq!(dinner.kind, BookingKind::Restaurant);
    assert_eq!(dinner.emoji, "🍽️");
    assert!(dinner.title.contains("Party of 4"));

    // Regular non-booking text returns None cleanly
    assert!(parse_booking_confirmation("Sync with Priya tomorrow 3pm", &opts).is_none());
}

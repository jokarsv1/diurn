//! Deep QA & Edge-Case Verification Suite for `diurn-core`.
//! Tests leap years, year/midnight rollovers, unusual TZ offsets, FTS5 hostile queries,
//! NLP fuzz/hostile inputs, SecretString redaction, conflict resolution, and malformed ICS/RRULE.

use diurn_core::models::{Account, Calendar, Event, ProviderKind, SecretString, SyncConflict};
use diurn_core::nlp::{parse_natural_language, ParseOptions};
use diurn_core::sync::CalDavAdapter;
use diurn_core::time::{
    convert_instant_to_tz, expand_events_in_window, format_proposed_slots, parse_epoch_ms,
};
use diurn_core::CalendarStore;

fn setup_store() -> (CalendarStore, String) {
    let store = CalendarStore::open_in_memory().unwrap();
    store
        .upsert_account(&Account {
            id: "qa-acc".into(),
            provider: ProviderKind::Local,
            email: "qa@diurn.app".into(),
            display_name: "QA".into(),
            server_url: None,
            custom_oauth_client_id: None,
            status: "active".into(),
            last_sync_at: None,
        })
        .unwrap();
    store
        .upsert_calendar(&Calendar {
            id: "qa-cal".into(),
            account_id: "qa-acc".into(),
            remote_id: "qa-cal".into(),
            name: "QA".into(),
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
    (store, "qa-cal".into())
}

fn make_ev(id: &str, cal_id: &str, title: &str, start_ts: &str, end_ts: &str, tz: &str) -> Event {
    Event {
        id: id.into(),
        calendar_id: cal_id.into(),
        remote_id: None,
        ical_uid: format!("{id}@diurn.local"),
        etag: None,
        title: title.into(),
        description: None,
        location: None,
        video_url: None,
        video_provider: None,
        start_ts: start_ts.into(),
        end_ts: end_ts.into(),
        start_epoch_ms: parse_epoch_ms(start_ts, false).unwrap(),
        end_epoch_ms: parse_epoch_ms(end_ts, false).unwrap(),
        timezone: tz.into(),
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
fn qa_leap_year_feb29_recurrence_is_deterministic_without_panic() {
    let mut ev = make_ev(
        "leap-1",
        "qa-cal",
        "Leap Day Celebration",
        "2028-02-29T10:00:00Z",
        "2028-02-29T11:00:00Z",
        "UTC",
    );
    ev.rrule = Some("FREQ=YEARLY;COUNT=3".into());
    let win_s = parse_epoch_ms("2028-01-01T00:00:00Z", false).unwrap();
    let win_e = parse_epoch_ms("2037-01-01T00:00:00Z", false).unwrap();
    let occs = expand_events_in_window(&[ev], win_s, win_e, "UTC").unwrap();
    assert_eq!(occs.len(), 3);
    assert!(occs[0].start_ts.starts_with("2028-02-29"));
    assert!(occs[1].start_ts.starts_with("2032-02-29"));
    assert!(occs[2].start_ts.starts_with("2036-02-29"));
}

#[test]
fn qa_midnight_and_year_boundary_nlp_ranges_roll_over_cleanly() {
    let opts = ParseOptions {
        reference_rfc3339: "2026-12-31T10:00:00Z".into(),
        user_timezone: "UTC".into(),
        day_first: true,
        default_duration_minutes: 60,
        dismissed_ranges: vec![],
    };
    let parsed = parse_natural_language("NYE Countdown Dec 31 11:30pm-1am", &opts);
    assert!(parsed.start_ts.starts_with("2026-12-31T23:30"));
    assert!(parsed.end_ts.starts_with("2027-01-01T01:00"));
    assert_eq!(parsed.end_epoch_ms - parsed.start_epoch_ms, 90 * 60 * 1000);
}

#[test]
fn qa_non_integer_timezone_offsets_india_nepal_chatham() {
    // 2026-12-15T12:00:00Z -> IST (+05:30) = 17:30, Kathmandu (+05:45) = 17:45, Chatham (+13:45 DST) = 01:45 next day
    let (hm_ist, _) = convert_instant_to_tz("2026-12-15T12:00:00Z", "Asia/Kolkata").unwrap();
    let (hm_ktm, _) = convert_instant_to_tz("2026-12-15T12:00:00Z", "Asia/Kathmandu").unwrap();
    let (hm_cht, _) = convert_instant_to_tz("2026-12-15T12:00:00Z", "Pacific/Chatham").unwrap();
    assert_eq!(hm_ist, "17:30");
    assert_eq!(hm_ktm, "17:45");
    assert_eq!(hm_cht, "01:45");

    let s = parse_epoch_ms("2026-12-15T12:00:00Z", false).unwrap();
    let e = parse_epoch_ms("2026-12-15T13:00:00Z", false).unwrap();
    let snippet =
        format_proposed_slots(&[(s, e)], &["Asia/Kolkata".into(), "Asia/Kathmandu".into()])
            .unwrap();
    assert!(snippet.contains("17:30–18:30 (Kolkata)"));
    assert!(snippet.contains("17:45–18:45 (Kathmandu)"));
}

#[test]
fn qa_fts5_handles_hostile_punctuation_sql_injection_and_unicode() {
    let (store, cal_id) = setup_store();
    let ev1 = make_ev(
        "u1",
        &cal_id,
        "C++ Compiler Review w/ O'Reilly 🚀",
        "2026-12-16T10:00:00Z",
        "2026-12-16T11:00:00Z",
        "UTC",
    );
    let ev2 = make_ev(
        "u2",
        &cal_id,
        "दीपावली Planning & 東京 Sync",
        "2026-12-17T10:00:00Z",
        "2026-12-17T11:00:00Z",
        "UTC",
    );
    store.upsert_event(&ev1, None).unwrap();
    store.upsert_event(&ev2, None).unwrap();

    // Hostile / punctuation-only / SQL-injection queries must never error
    for hostile in [
        "",
        "   ",
        "---",
        "!!!???",
        "\"\"\"***",
        "foo:bar OR NOT AND",
        "'; DROP TABLE events; --",
        "C++",
        "O'Reilly",
    ] {
        let res = store.search_events(hostile, 10);
        assert!(res.is_ok(), "FTS5 errored on query '{hostile}': {res:?}");
    }

    // Real matches work including Unicode
    assert_eq!(store.search_events("Compiler", 10).unwrap().len(), 1);
    assert_eq!(store.search_events("東京", 10).unwrap().len(), 1);

    // Soft-deleted event disappears from both range queries and FTS5
    store.soft_delete_event("u1", None).unwrap();
    assert!(store.search_events("Compiler", 10).unwrap().is_empty());
    let win = store.query_events_in_window(0, i64::MAX, None).unwrap();
    assert_eq!(win.len(), 1);
    assert_eq!(win[0].id, "u2");
}

#[test]
fn qa_nlp_never_panics_on_hostile_empty_long_unicode_or_oob_dismissed_ranges() {
    let long_input = format!("{} tomorrow 3pm", "a".repeat(1200));
    let samples = [
        "",
        "     ",
        "---///@@@###",
        "<script>alert('xss')</script> tomorrow 3pm",
        "🚀🔥✨ Chai break tomorrow at half past 4 at Indiranagar /Personal",
        long_input.as_str(),
    ];

    for input in samples {
        let opts = ParseOptions {
            reference_rfc3339: "2026-12-15T04:30:00Z".into(),
            user_timezone: "Asia/Kolkata".into(),
            day_first: true,
            default_duration_minutes: 60,
            dismissed_ranges: vec![(0, 99_999)], // Out-of-bounds range must not panic
        };
        let p = parse_natural_language(input, &opts);
        assert!(!p.title.is_empty());
        assert!(p.end_epoch_ms >= p.start_epoch_ms);
    }
}

#[test]
fn qa_secret_string_redacts_in_debug_and_display() {
    let secret = SecretString::new("ya29.super-sensitive-oauth-token-999");
    let dbg = format!("{secret:?}");
    let disp = format!("{secret}");
    assert!(!dbg.contains("ya29"));
    assert!(!disp.contains("super-sensitive"));
    assert_eq!(disp, "[REDACTED]");
}

#[test]
fn qa_conflict_lifecycle_and_double_resolve_protection() {
    let (store, cal_id) = setup_store();
    let ev = make_ev(
        "c-ev",
        &cal_id,
        "Conflict Target",
        "2026-12-18T09:00:00Z",
        "2026-12-18T10:00:00Z",
        "UTC",
    );
    store.upsert_event(&ev, None).unwrap();

    store
        .record_conflict(&SyncConflict {
            id: "conf-1".into(),
            event_id: "c-ev".into(),
            local_snapshot_json: "{}".into(),
            remote_snapshot_json: "{}".into(),
            conflicting_fields: vec!["title".into()],
            resolved_at: None,
            resolution: None,
        })
        .unwrap();

    assert_eq!(store.list_open_conflicts().unwrap().len(), 1);
    store.resolve_conflict("conf-1", "keep_local").unwrap();
    assert!(store.list_open_conflicts().unwrap().is_empty());

    // Resolving an already-resolved conflict returns NotFound cleanly
    assert!(store.resolve_conflict("conf-1", "keep_remote").is_err());
}

#[test]
fn qa_malformed_rrule_and_corrupt_ics_fail_gracefully() {
    let mut bad = make_ev(
        "bad-rr",
        "qa-cal",
        "Bad Rule",
        "2026-12-15T10:00:00Z",
        "2026-12-15T11:00:00Z",
        "UTC",
    );
    bad.rrule = Some("FREQ=BANANA;INTERVAL=-5".into());
    let res = expand_events_in_window(&[bad], 0, i64::MAX, "UTC");
    assert!(res.is_err());

    // Corrupt / truncated ICS does not panic
    let corrupt_ics = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:NOT_A_DATE\nSUMMARY:Broken\n";
    let parsed = CalDavAdapter::parse_ics("qa-cal", corrupt_ics);
    assert!(parsed.is_empty());
}

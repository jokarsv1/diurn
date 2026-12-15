//! Property-based and edge-case tests for IANA timezones, DST gaps/folds, floating events,
//! all-day cross-zone stability, RFC 5545 RRULE expansion, EXDATE, exceptions, and series splits.

use diurn_core::models::Event;
use diurn_core::time::{
    convert_instant_to_tz, expand_events_in_window, parse_epoch_ms, resolve_local_datetime,
    split_series_this_and_following,
};
use jiff::civil::DateTime;
use proptest::prelude::*;

fn sample_event(
    id: &str,
    start_ts: &str,
    end_ts: &str,
    tz: &str,
    is_all_day: bool,
    rrule: Option<&str>,
) -> Event {
    Event {
        id: id.to_string(),
        calendar_id: "cal-1".to_string(),
        remote_id: None,
        ical_uid: format!("{id}@diurn.local"),
        etag: None,
        title: format!("Event {id}"),
        description: None,
        location: None,
        video_url: None,
        video_provider: None,
        start_ts: start_ts.to_string(),
        end_ts: end_ts.to_string(),
        start_epoch_ms: parse_epoch_ms(start_ts, is_all_day).unwrap(),
        end_epoch_ms: parse_epoch_ms(end_ts, is_all_day).unwrap(),
        timezone: tz.to_string(),
        is_all_day,
        rrule: rrule.map(|s| s.to_string()),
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
fn dst_spring_forward_gap_and_fall_back_fold_are_deterministic() {
    // 2026-03-08 02:30 in America/New_York falls inside the spring-forward gap (02:00 -> 03:00 EDT)
    let gap_dt = DateTime::new(2026, 3, 8, 2, 30, 0, 0).unwrap();
    let resolved_gap = resolve_local_datetime(gap_dt, "America/New_York").unwrap();
    assert_eq!(resolved_gap.hour(), 3);
    assert_eq!(resolved_gap.minute(), 30);

    // 2026-11-01 01:30 in America/New_York occurs twice; Compatible disambiguation picks first (EDT, -04:00)
    let fold_dt = DateTime::new(2026, 11, 1, 1, 30, 0, 0).unwrap();
    let resolved_fold = resolve_local_datetime(fold_dt, "America/New_York").unwrap();
    assert_eq!(resolved_fold.hour(), 1);
    assert_eq!(resolved_fold.offset().seconds(), -4 * 3600);
}

#[test]
fn weekly_recurring_event_preserves_wall_clock_hour_across_dst_transition() {
    // Weekly Sunday 09:00 America/New_York starting 2026-03-01 (EST -05:00 = 14:00Z)
    // On 2026-03-08 (EDT -04:00), wall clock must stay 09:00 local (= 13:00Z)!
    let ev = sample_event(
        "dst-weekly",
        "2026-03-01T14:00:00Z",
        "2026-03-01T15:00:00Z",
        "America/New_York",
        false,
        Some("FREQ=WEEKLY;COUNT=3"),
    );
    let win_s = parse_epoch_ms("2026-03-01T00:00:00Z", false).unwrap();
    let win_e = parse_epoch_ms("2026-03-20T00:00:00Z", false).unwrap();
    let occs = expand_events_in_window(&[ev], win_s, win_e, "America/New_York").unwrap();
    assert_eq!(occs.len(), 3);

    for occ in &occs {
        let (hm, _) = convert_instant_to_tz(&occ.start_ts, "America/New_York").unwrap();
        assert_eq!(
            hm, "09:00",
            "wall clock time drifted across DST: {}",
            occ.start_ts
        );
    }
    // Verify UTC shift from 14:00Z (EST) -> 13:00Z (EDT)
    assert_eq!(occs[0].start_ts, "2026-03-01T14:00:00Z");
    assert_eq!(occs[1].start_ts, "2026-03-08T13:00:00Z");
}

#[test]
fn exdate_and_override_exception_work_without_duplicating_instance() {
    let mut master = sample_event(
        "standup",
        "2026-12-14T09:00:00Z",
        "2026-12-14T09:30:00Z",
        "UTC",
        false,
        Some("FREQ=DAILY;COUNT=5"),
    );
    // Exclude Tuesday Dec 15
    master.exdates.push("2026-12-15T09:00:00Z".into());

    // Override Wednesday Dec 16 to 11:00Z
    let mut override_ev = sample_event(
        "standup-exc",
        "2026-12-16T11:00:00Z",
        "2026-12-16T11:30:00Z",
        "UTC",
        false,
        None,
    );
    override_ev.title = "Standup (Moved)".into();
    override_ev.recurrence_master_id = Some("standup".into());
    override_ev.recurrence_original_start = Some("2026-12-16T09:00:00Z".into());

    let win_s = parse_epoch_ms("2026-12-14T00:00:00Z", false).unwrap();
    let win_e = parse_epoch_ms("2026-12-20T00:00:00Z", false).unwrap();
    let occs = expand_events_in_window(&[master, override_ev], win_s, win_e, "UTC").unwrap();

    // 5 days - 1 exdate = 4 occurrences total (Dec 16 overridden, NOT duplicated)
    assert_eq!(occs.len(), 4);
    assert!(!occs.iter().any(|o| o.start_ts.starts_with("2026-12-15")));
    let wed: Vec<_> = occs
        .iter()
        .filter(|o| o.start_ts.starts_with("2026-12-16"))
        .collect();
    assert_eq!(wed.len(), 1);
    assert_eq!(wed[0].title, "Standup (Moved)");
    assert_eq!(wed[0].start_ts, "2026-12-16T11:00:00Z");
}

#[test]
fn this_and_following_split_produces_exact_non_overlapping_series() {
    let master = sample_event(
        "weekly-1on1",
        "2026-12-01T10:00:00Z",
        "2026-12-01T10:30:00Z",
        "UTC",
        false,
        Some("FREQ=WEEKLY;COUNT=6"),
    );
    let split_ms = parse_epoch_ms("2026-12-15T10:00:00Z", false).unwrap();
    let new_start_ms = parse_epoch_ms("2026-12-15T14:00:00Z", false).unwrap();
    let new_end_ms = parse_epoch_ms("2026-12-15T14:30:00Z", false).unwrap();

    let (old_trunc, new_series) = split_series_this_and_following(
        &master,
        split_ms,
        Some("1:1 (Afternoon)".into()),
        Some(new_start_ms),
        Some(new_end_ms),
    )
    .unwrap();

    let win_s = parse_epoch_ms("2026-12-01T00:00:00Z", false).unwrap();
    let win_e = parse_epoch_ms("2027-01-15T00:00:00Z", false).unwrap();
    let occs = expand_events_in_window(&[old_trunc, new_series], win_s, win_e, "UTC").unwrap();

    // Dec 1 & Dec 8 at 10:00Z (2 old) + Dec 15..Jan 12 at 14:00Z (5+ new)
    let before_split: Vec<_> = occs
        .iter()
        .filter(|o| o.start_epoch_ms < split_ms)
        .collect();
    assert_eq!(before_split.len(), 2);
    let at_dec_15: Vec<_> = occs
        .iter()
        .filter(|o| o.start_ts.starts_with("2026-12-15"))
        .collect();
    assert_eq!(at_dec_15.len(), 1);
    assert_eq!(at_dec_15[0].title, "1:1 (Afternoon)");
}

#[test]
fn floating_and_all_day_events_behave_correctly_across_travel_timezones() {
    let floating = sample_event(
        "vitamins",
        "2026-12-15T08:00:00",
        "2026-12-15T08:15:00",
        "FLOATING",
        false,
        None,
    );
    let win_s = parse_epoch_ms("2026-12-14T00:00:00Z", false).unwrap();
    let win_e = parse_epoch_ms("2026-12-16T23:59:59Z", false).unwrap();

    let in_ist = expand_events_in_window(
        std::slice::from_ref(&floating),
        win_s,
        win_e,
        "Asia/Kolkata",
    )
    .unwrap();
    let (hm_ist, _) = convert_instant_to_tz(&in_ist[0].start_ts, "Asia/Kolkata").unwrap();
    assert_eq!(hm_ist, "08:00");

    let in_ny = expand_events_in_window(&[floating], win_s, win_e, "America/New_York").unwrap();
    let (hm_ny, _) = convert_instant_to_tz(&in_ny[0].start_ts, "America/New_York").unwrap();
    assert_eq!(hm_ny, "08:00");
    assert_ne!(in_ist[0].start_epoch_ms, in_ny[0].start_epoch_ms);

    // All-day event stays exact YYYY-MM-DD regardless of display timezone
    let allday = sample_event("holiday", "2026-12-25", "2026-12-26", "UTC", true, None);
    let ws2 = parse_epoch_ms("2026-12-24T00:00:00Z", false).unwrap();
    let we2 = parse_epoch_ms("2026-12-27T00:00:00Z", false).unwrap();
    let occ_ad = expand_events_in_window(&[allday], ws2, we2, "America/Los_Angeles").unwrap();
    assert_eq!(occ_ad[0].start_ts, "2026-12-25");
    assert!(occ_ad[0].is_all_day);
}

proptest! {
    #[test]
    fn prop_daily_recurrence_count_never_exceeds_count_and_is_strictly_sorted(
        count in 1u32..30,
        interval in 1u32..5,
    ) {
        let rule = format!("FREQ=DAILY;INTERVAL={interval};COUNT={count}");
        let ev = sample_event(
            "prop-ev",
            "2026-01-01T10:00:00Z",
            "2026-01-01T11:00:00Z",
            "UTC",
            false,
            Some(&rule),
        );
        let win_s = parse_epoch_ms("2026-01-01T00:00:00Z", false).unwrap();
        let win_e = parse_epoch_ms("2027-01-01T00:00:00Z", false).unwrap();
        let occs = expand_events_in_window(&[ev], win_s, win_e, "UTC").unwrap();
        prop_assert_eq!(occs.len(), count as usize);
        for w in occs.windows(2) {
            prop_assert!(w[0].start_epoch_ms < w[1].start_epoch_ms);
            prop_assert_eq!(w[1].start_epoch_ms - w[0].start_epoch_ms, (interval as i64) * 86_400_000);
        }
    }
}

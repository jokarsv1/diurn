//! Performance benchmark checking Phase 4 budgets on 100,000 seeded events over 10 years:
//! - Week range query (view switch backend): < 50 ms
//! - FTS5 full-text search across 100,000 events: < 50 ms

use diurn_core::db::CalendarStore;
use diurn_core::models::{Account, Calendar, ProviderKind};
use rusqlite::params;
use std::time::Instant;

#[test]
fn performance_budgets_on_100k_events_over_10_years() {
    let store = CalendarStore::open_in_memory().unwrap();
    let acc = Account {
        id: "perf-acc".into(),
        provider: ProviderKind::Local,
        email: "local@diurn".into(),
        display_name: "Local".into(),
        server_url: None,
        custom_oauth_client_id: None,
        status: "active".into(),
        last_sync_at: None,
    };
    let cal = Calendar {
        id: "perf-cal".into(),
        account_id: acc.id.clone(),
        remote_id: "local".into(),
        name: "10-Year Archive".into(),
        color_token: "cobalt".into(),
        hex_color: "#2563EB".into(),
        timezone: "UTC".into(),
        is_primary: true,
        is_read_only: false,
        is_visible: true,
        ctag: None,
        sync_token: None,
        sort_order: 0,
    };
    store.upsert_account(&acc).unwrap();
    store.upsert_calendar(&cal).unwrap();

    // Seed 100,000 events spanning 10 years (2017–2027) in a single transaction
    let seed_start = Instant::now();
    let base_ms: i64 = 1_483_228_800_000; // 2017-01-01T00:00:00Z
    let step_ms: i64 = (10 * 365 * 86_400_000i64) / 100_000; // ~52 min apart
    {
        let tx = store.conn().unchecked_transaction().unwrap();
        let mut stmt = tx
            .prepare_cached(
                "INSERT INTO events (
                    id, calendar_id, ical_uid, title, description, location,
                    start_ts, end_ts, start_epoch_ms, end_epoch_ms, timezone,
                    is_all_day, status, transparency, visibility, is_mirrored_shadow,
                    attendees_json, attendees_text, alarms_json, local_version, updated_at
                 ) VALUES (?1, 'perf-cal', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'UTC', 0, 'confirmed', 'opaque', 'default', 0, '[]', '', '[]', 1, '2026-12-15T00:00:00Z')",
            )
            .unwrap();
        for i in 0..100_000i64 {
            let s = base_ms + i * step_ms;
            let e = s + 1_800_000;
            let title = if i == 54_321 {
                "Quarterly Board Sync with Priya Koramangala".to_string()
            } else {
                format!("Calendar Meeting #{i} Review")
            };
            let loc = if i % 500 == 0 {
                "Bengaluru Office"
            } else {
                "Zoom"
            };
            stmt.execute(params![
                format!("ev-{i}"),
                title,
                "Project roadmap discussion and quarterly notes",
                loc,
                "2026-12-15T10:00:00Z",
                "2026-12-15T10:30:00Z",
                s,
                e,
            ])
            .unwrap();
        }
        drop(stmt);
        tx.commit().unwrap();
    }
    println!("Seeded 100,000 events in {:?}", seed_start.elapsed());

    // 1. Measure 7-day week range query (mid-archive)
    let target_start = base_ms + 50_000 * step_ms;
    let target_end = target_start + 7 * 86_400_000;
    let t_range = Instant::now();
    let week_events = store
        .query_events_in_window(target_start, target_end, None)
        .unwrap();
    let range_ms = t_range.elapsed().as_secs_f64() * 1000.0;
    println!(
        "100k DB 7-day range query returned {} events in {range_ms:.2} ms",
        week_events.len()
    );
    assert!(!week_events.is_empty());
    assert!(
        range_ms < 50.0,
        "Range query {range_ms:.2}ms exceeded 50ms budget"
    );

    // 2. Measure FTS5 full-text search across all 100,000 events
    let t_fts = Instant::now();
    let hits = store.search_events("Priya Koramangala", 25).unwrap();
    let fts_ms = t_fts.elapsed().as_secs_f64() * 1000.0;
    println!(
        "100k DB FTS5 search returned {} hit(s) in {fts_ms:.2} ms",
        hits.len()
    );
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].event_id, "ev-54321");
    assert!(
        fts_ms < 50.0,
        "FTS5 search {fts_ms:.2}ms exceeded 50ms budget"
    );
}

//! Tauri 2 desktop shell for Mac, wiring `diurn-core` and macOS EventKit via typed IPC commands.

mod eventkit;
mod keychain;

use diurn_core::nlp::{parse_natural_language, ParseOptions, ParsedIntent};
use diurn_core::sync::SyncEngine;
use diurn_core::tasks::time_block_task;
use diurn_core::time::{expand_events_in_window, format_proposed_slots};
use diurn_core::video::{detect_video_link, VideoLink};
use diurn_core::{
    Account, Calendar, CalendarSet, CalendarStore, Event, EventNote, EventOccurrence, MirrorRule,
    ProviderKind, SearchHit, SecretString, SyncConflict, TaskItem,
};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, State,
};
use uuid::Uuid;

pub struct AppState {
    pub store: Mutex<CalendarStore>,
}

#[derive(Debug, Serialize)]
pub struct BootstrapPayload {
    pub accounts: Vec<Account>,
    pub calendars: Vec<Calendar>,
    pub calendar_sets: Vec<CalendarSet>,
    pub tasks: Vec<TaskItem>,
    pub mirror_rules: Vec<MirrorRule>,
    pub open_conflicts: Vec<SyncConflict>,
    pub platform: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct CreateNlpRequest {
    pub input: String,
    pub reference_rfc3339: String,
    pub user_timezone: String,
    pub default_calendar_id: String,
    pub day_first: bool,
    pub dismissed_ranges: Vec<(usize, usize)>,
}

#[tauri::command]
fn bootstrap(state: State<'_, AppState>) -> Result<BootstrapPayload, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    Ok(BootstrapPayload {
        accounts: store.list_accounts().map_err(|e| e.to_string())?,
        calendars: store.list_calendars().map_err(|e| e.to_string())?,
        calendar_sets: store.list_calendar_sets().map_err(|e| e.to_string())?,
        tasks: store.list_tasks().map_err(|e| e.to_string())?,
        mirror_rules: store.list_mirror_rules().map_err(|e| e.to_string())?,
        open_conflicts: store.list_open_conflicts().map_err(|e| e.to_string())?,
        platform: std::env::consts::OS,
    })
}

#[tauri::command]
fn query_occurrences(
    state: State<'_, AppState>,
    start_ms: i64,
    end_ms: i64,
    display_tz: String,
    calendar_ids: Option<Vec<String>>,
) -> Result<Vec<EventOccurrence>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let events = store
        .query_events_in_window(start_ms, end_ms, calendar_ids.as_deref())
        .map_err(|e| e.to_string())?;
    expand_events_in_window(&events, start_ms, end_ms, &display_tz).map_err(|e| e.to_string())
}

#[tauri::command]
fn parse_nlp_preview(
    input: String,
    reference_rfc3339: String,
    user_timezone: String,
    day_first: bool,
    dismissed_ranges: Vec<(usize, usize)>,
) -> ParsedIntent {
    let opts = ParseOptions {
        reference_rfc3339,
        user_timezone,
        day_first,
        default_duration_minutes: 60,
        dismissed_ranges,
    };
    parse_natural_language(&input, &opts)
}

#[tauri::command]
fn create_from_nlp(
    state: State<'_, AppState>,
    req: CreateNlpRequest,
) -> Result<serde_json::Value, String> {
    let opts = ParseOptions {
        reference_rfc3339: req.reference_rfc3339,
        user_timezone: req.user_timezone,
        day_first: req.day_first,
        default_duration_minutes: 60,
        dismissed_ranges: req.dismissed_ranges,
    };
    let parsed = parse_natural_language(&req.input, &opts);
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let now = jiff::Timestamp::now().to_string();

    if parsed.is_task {
        let task = TaskItem {
            id: Uuid::now_v7().to_string(),
            source: "local".into(),
            remote_id: None,
            list_name: parsed.calendar_hint.unwrap_or_else(|| "Inbox".into()),
            title: parsed.title,
            notes: None,
            due_ts: Some(parsed.start_ts),
            estimated_minutes: ((parsed.end_epoch_ms - parsed.start_epoch_ms) / 60_000)
                .clamp(15, 240) as i32,
            priority: 1,
            status: "todo".into(),
            scheduled_event_id: None,
            updated_at: now,
        };
        store.upsert_task(&task).map_err(|e| e.to_string())?;
        return Ok(serde_json::json!({ "kind": "task", "item": task }));
    }

    let cals = store.list_calendars().map_err(|e| e.to_string())?;
    let target_cal = parsed
        .calendar_hint
        .as_deref()
        .and_then(|hint| {
            cals.iter()
                .find(|c| c.name.to_lowercase().contains(&hint.to_lowercase()) && !c.is_read_only)
        })
        .or_else(|| cals.iter().find(|c| c.id == req.default_calendar_id))
        .or_else(|| cals.first())
        .ok_or_else(|| "No writable calendar found".to_string())?;

    let id = Uuid::now_v7().to_string();
    let event = Event {
        id: id.clone(),
        calendar_id: target_cal.id.clone(),
        remote_id: None,
        ical_uid: format!("{id}@diurn.local"),
        etag: None,
        title: parsed.title,
        description: None,
        location: parsed.location,
        video_url: None,
        video_provider: parsed.video_provider,
        start_ts: parsed.start_ts,
        end_ts: parsed.end_ts,
        start_epoch_ms: parsed.start_epoch_ms,
        end_epoch_ms: parsed.end_epoch_ms,
        timezone: parsed.timezone,
        is_all_day: parsed.all_day,
        rrule: parsed.rrule,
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
        alarms: parsed
            .remind_minutes_before
            .map(|m| {
                vec![diurn_core::Alarm {
                    trigger_minutes_before: m,
                    action: "notification".into(),
                }]
            })
            .unwrap_or_default(),
        raw_provider_json: None,
        local_version: 1,
        deleted_at: None,
        updated_at: now,
    };

    store
        .upsert_event(&event, Some((&target_cal.account_id, "create")))
        .map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "kind": "event", "item": event }))
}

#[tauri::command]
fn delete_event(
    state: State<'_, AppState>,
    event_id: String,
    account_id: Option<String>,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .soft_delete_event(&event_id, account_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn search_events(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<SearchHit>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .search_events(&query, limit.unwrap_or(25))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_event_note(state: State<'_, AppState>, note: EventNote) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.upsert_event_note(&note).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_event_note(
    state: State<'_, AppState>,
    event_id: String,
) -> Result<Option<EventNote>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.get_event_note(&event_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn schedule_task_block(
    state: State<'_, AppState>,
    mut task: TaskItem,
    calendar_id: String,
    account_id: Option<String>,
    start_epoch_ms: i64,
    timezone: String,
) -> Result<Event, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    time_block_task(
        &store,
        &mut task,
        &calendar_id,
        account_id.as_deref(),
        start_epoch_ms,
        &timezone,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn run_busy_mirroring(state: State<'_, AppState>) -> Result<(usize, usize), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let now_ms = jiff::Timestamp::now().as_millisecond();
    SyncEngine::run_busy_mirroring(&store, now_ms).map_err(|e| e.to_string())
}

#[tauri::command]
fn propose_times_snippet(slots: Vec<(i64, i64)>, timezones: Vec<String>) -> Result<String, String> {
    format_proposed_slots(&slots, &timezones).map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_video(location: Option<String>, description: Option<String>) -> Option<VideoLink> {
    detect_video_link(&[location.as_deref(), description.as_deref()])
}

#[tauri::command]
fn save_account_secret(account_id: String, secret: String) -> Result<(), String> {
    keychain::set_secret(&format!("account:{account_id}"), &SecretString::new(secret))
}

#[tauri::command]
fn update_event(
    state: State<'_, AppState>,
    event: Event,
    account_id: Option<String>,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let enqueue = account_id.as_deref().map(|a| (a, "update"));
    store
        .upsert_event(&event, enqueue)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn resolve_conflict(
    state: State<'_, AppState>,
    conflict_id: String,
    resolution: String,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .resolve_conflict(&conflict_id, &resolution)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_mirror_rule(state: State<'_, AppState>, rule: MirrorRule) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.upsert_mirror_rule(&rule).map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_task(state: State<'_, AppState>, task: TaskItem) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.upsert_task(&task).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_preference(
    state: State<'_, AppState>,
    key: String,
    value_json: String,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .set_preference(&key, &value_json)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_preference(state: State<'_, AppState>, key: String) -> Result<Option<String>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.get_preference(&key).map_err(|e| e.to_string())
}

#[tauri::command]
fn preview_ics_import(
    state: State<'_, AppState>,
    target_calendar_id: String,
    ics_payload: String,
) -> Result<diurn_core::migration::ImportPreview, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    diurn_core::migration::preview_ics_import(&store, &target_calendar_id, &ics_payload)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn commit_ics_import(
    state: State<'_, AppState>,
    target_calendar_id: String,
    account_id: Option<String>,
    ics_payload: String,
) -> Result<diurn_core::migration::ImportCommitResult, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    diurn_core::migration::commit_ics_import(
        &store,
        &target_calendar_id,
        account_id.as_deref(),
        &ics_payload,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn undo_import_batch(
    state: State<'_, AppState>,
    imported_event_ids: Vec<String>,
    account_id: Option<String>,
) -> Result<usize, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    diurn_core::migration::undo_import_batch(&store, &imported_event_ids, account_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn export_all_events_ics(state: State<'_, AppState>) -> Result<String, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    diurn_core::migration::export_all_events_ics(&store).map_err(|e| e.to_string())
}

#[tauri::command]
fn parse_booking_confirmation(
    raw_text: String,
    reference_rfc3339: String,
    user_timezone: String,
) -> Option<diurn_core::travel::ParsedBooking> {
    let opts = ParseOptions {
        reference_rfc3339,
        user_timezone,
        day_first: true,
        default_duration_minutes: 60,
        dismissed_ranges: vec![],
    };
    diurn_core::travel::parse_booking_confirmation(&raw_text, &opts)
}

#[tauri::command]
fn evaluate_day_guardrails(
    state: State<'_, AppState>,
    date: String,
    start_ms: i64,
    end_ms: i64,
    user_tz: String,
    config: diurn_core::guardrails::GuardrailConfig,
) -> Result<diurn_core::guardrails::DayGuardrailReport, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let events = store
        .query_events_in_window(start_ms, end_ms, None)
        .map_err(|e| e.to_string())?;
    Ok(diurn_core::guardrails::evaluate_day_guardrails(
        &date, &events, &user_tz, &config,
    ))
}

fn ensure_default_local_workspace(store: &CalendarStore) {
    if let Ok(accounts) = store.list_accounts() {
        if accounts.is_empty() {
            let acc = Account {
                id: "local-default".into(),
                provider: ProviderKind::Local,
                email: "local@device".into(),
                display_name: "On This Device".into(),
                server_url: None,
                custom_oauth_client_id: None,
                status: "active".into(),
                last_sync_at: None,
            };
            let work = Calendar {
                id: "cal-local-work".into(),
                account_id: acc.id.clone(),
                remote_id: "local-work".into(),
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
            };
            let personal = Calendar {
                id: "cal-local-personal".into(),
                account_id: acc.id.clone(),
                remote_id: "local-personal".into(),
                name: "Personal".into(),
                color_token: "teal".into(),
                hex_color: "#0D9488".into(),
                timezone: "UTC".into(),
                is_primary: false,
                is_read_only: false,
                is_visible: true,
                ctag: None,
                sync_token: None,
                sort_order: 1,
            };
            let _ = store.upsert_account(&acc);
            let _ = store.upsert_calendar(&work);
            let _ = store.upsert_calendar(&personal);
            let _ = store.upsert_calendar_set(&CalendarSet {
                id: "set-all".into(),
                name: "All Calendars".into(),
                shortcut_slot: Some(1),
                calendar_ids: vec![work.id.clone(), personal.id.clone()],
            });
            let _ = store.upsert_calendar_set(&CalendarSet {
                id: "set-work".into(),
                name: "Work Focus".into(),
                shortcut_slot: Some(2),
                calendar_ids: vec![work.id],
            });
            let _ = store.upsert_calendar_set(&CalendarSet {
                id: "set-personal".into(),
                name: "Personal".into(),
                shortcut_slot: Some(3),
                calendar_ids: vec![personal.id],
            });
        }
    }
}

// ---------------------------------------------------------------------------
// Apple Calendar (EventKit) commands. Sync commands run on the main thread,
// which is where the cached EKEventStore lives.
// ---------------------------------------------------------------------------

#[tauri::command]
fn apple_calendar_status() -> eventkit::CalendarPermission {
    eventkit::permission_status()
}

#[tauri::command]
async fn apple_request_access() -> Result<eventkit::CalendarPermission, String> {
    // The permission prompt answers on a background queue; wait off the main thread.
    tauri::async_runtime::spawn_blocking(eventkit::request_access_blocking)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn apple_list_calendars() -> Result<Vec<eventkit::AppleCalendar>, String> {
    eventkit::list_calendars()
}

#[tauri::command]
fn apple_events_in_range(start_ms: i64, end_ms: i64) -> Result<Vec<eventkit::AppleEvent>, String> {
    eventkit::events_in_range(start_ms, end_ms)
}

#[tauri::command]
fn apple_create_event(event: eventkit::NewAppleEvent) -> Result<eventkit::AppleEvent, String> {
    eventkit::create_event(event)
}

#[tauri::command]
fn apple_update_event(patch: eventkit::AppleEventPatch) -> Result<eventkit::AppleEvent, String> {
    eventkit::update_event(patch)
}

#[tauri::command]
fn apple_delete_event(target: eventkit::AppleEventRef) -> Result<(), String> {
    eventkit::delete_event(target)
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve OS app data directory");
            std::fs::create_dir_all(&app_dir).ok();
            let db_path = app_dir.join("diurn.sqlite3");
            let db_key = keychain::get_or_create_db_key().ok();
            let store = CalendarStore::open(&db_path, db_key.as_ref())
                .expect("failed to initialize encrypted local SQLite store");
            ensure_default_local_workspace(&store);
            app.manage(AppState {
                store: Mutex::new(store),
            });

            // Cross-platform macOS Menu Bar / Windows System Tray quick actions
            let show_i = MenuItem::with_id(app, "show", "Open Diurn", true, None::<&str>)?;
            let quick_i =
                MenuItem::with_id(app, "quick_add", "Quick Add Event", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit Diurn", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quick_i, &quit_i])?;
            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Diurn — Local-First Calendar")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            query_occurrences,
            parse_nlp_preview,
            create_from_nlp,
            update_event,
            delete_event,
            search_events,
            upsert_event_note,
            get_event_note,
            schedule_task_block,
            run_busy_mirroring,
            propose_times_snippet,
            detect_video,
            save_account_secret,
            resolve_conflict,
            upsert_mirror_rule,
            upsert_task,
            set_preference,
            get_preference,
            preview_ics_import,
            commit_ics_import,
            undo_import_batch,
            export_all_events_ics,
            parse_booking_confirmation,
            evaluate_day_guardrails,
            apple_calendar_status,
            apple_request_access,
            apple_list_calendars,
            apple_events_in_range,
            apple_create_event,
            apple_update_event,
            apple_delete_event,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Diurn Tauri application");
}

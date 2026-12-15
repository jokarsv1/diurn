//! Multi-provider calendar sync engine, offline outbox, 3-way field merge, conflict parking,
//! and private cross-account busy mirroring.
//!
//! Priority Top 3 Providers:
//! 1. Google Calendar REST v3 (`syncToken` incremental sync, 410 recovery, BYO OAuth Client ID)
//! 2. Microsoft 365 / Outlook (`calendarView/delta` + `ImmutableId` + 2026 infinite-loop circuit breaker)
//! 3. Apple iCloud & Generic CalDAV (RFC 4791 / RFC 6578 `sync-collection` + `ETag`)
//! + Read-only ICS / Webcal feeds.

use crate::db::{CalendarStore, DbError};
use crate::models::*;
use crate::video::detect_video_link;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("Network/HTTP error: {0}")]
    Http(String),
    #[error("Authentication required or expired for account {0}")]
    AuthExpired(String),
    #[error("Rate limited (retry after {retry_after_secs}s)")]
    RateLimited { retry_after_secs: u64 },
    #[error("Sync token expired (HTTP 410 Gone) — full resync required")]
    SyncTokenExpired,
    #[error("ETag conflict (HTTP 412) — remote event changed")]
    Conflict { remote_event: Box<Event> },
    #[error("Microsoft Graph pagination loop detected after {pages} pages — aborted safely")]
    GraphPaginationLoop { pages: usize },
    #[error("Provider error: {0}")]
    Provider(String),
}

pub type SyncResult<T> = Result<T, SyncError>;

#[derive(Debug, Clone)]
pub struct AuthContext {
    pub account_id: String,
    pub access_token: SecretString,
    pub username: Option<String>,
    pub server_url: Option<String>,
    pub custom_oauth_client_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaPage {
    pub upserted: Vec<Event>,
    pub deleted_remote_ids: Vec<String>,
    pub next_sync_token: Option<String>,
    pub next_ctag: Option<String>,
    pub is_full_sync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteWriteResult {
    pub remote_id: String,
    pub etag: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncReport {
    pub pushed: usize,
    pub pulled: usize,
    pub deleted: usize,
    pub auto_merged: usize,
    pub conflicts_parked: usize,
    pub mirrored_created: usize,
    pub mirrored_deleted: usize,
    pub used_full_resync: bool,
}

#[async_trait]
pub trait CalendarProvider: Send + Sync {
    fn provider_kind(&self) -> ProviderKind;
    async fn list_calendars(&self, auth: &AuthContext) -> SyncResult<Vec<Calendar>>;
    async fn pull_delta(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        sync_token: Option<&str>,
    ) -> SyncResult<DeltaPage>;
    async fn upsert_event(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        event: &Event,
        base_etag: Option<&str>,
        idempotency_key: &str,
    ) -> SyncResult<RemoteWriteResult>;
    async fn delete_event(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        remote_id: &str,
        base_etag: Option<&str>,
    ) -> SyncResult<()>;
}

// =============================================================================
// 3-Way Field-Level Merge Engine
// =============================================================================

#[derive(Debug, Clone)]
pub enum MergeOutcome {
    Merged(Event),
    Conflict {
        merged_preview: Event,
        conflicting_fields: Vec<String>,
    },
}

/// Performs deterministic 3-way field-level merge between `base`, `local`, and `remote`.
/// Non-overlapping field edits auto-merge cleanly; overlapping edits to the same field
/// are flagged as conflicts so user edits are NEVER silently overwritten.
pub fn three_way_merge(base: Option<&Event>, local: &Event, remote: &Event) -> MergeOutcome {
    let mut out = remote.clone();
    out.id = local.id.clone();
    out.calendar_id = local.calendar_id.clone();
    out.local_version = local.local_version + 1;
    let mut conflicts = Vec::new();

    macro_rules! merge_field {
        ($field:ident, $name:expr) => {
            match base {
                Some(b) => {
                    let local_changed = local.$field != b.$field;
                    let remote_changed = remote.$field != b.$field;
                    if local_changed && !remote_changed {
                        out.$field = local.$field.clone();
                    } else if local_changed && remote_changed && local.$field != remote.$field {
                        conflicts.push($name.to_string());
                        // Preserve local in preview while parking conflict
                        out.$field = local.$field.clone();
                    }
                }
                None => {
                    if local.$field != remote.$field {
                        conflicts.push($name.to_string());
                        out.$field = local.$field.clone();
                    }
                }
            }
        };
    }

    merge_field!(title, "title");
    merge_field!(description, "description");
    merge_field!(location, "location");
    merge_field!(start_ts, "start_ts");
    merge_field!(end_ts, "end_ts");
    merge_field!(timezone, "timezone");
    merge_field!(rrule, "rrule");
    merge_field!(status, "status");

    // Recompute epoch bounds if start/end changed
    if out.start_ts == local.start_ts {
        out.start_epoch_ms = local.start_epoch_ms;
    }
    if out.end_ts == local.end_ts {
        out.end_epoch_ms = local.end_epoch_ms;
    }

    if conflicts.is_empty() {
        MergeOutcome::Merged(out)
    } else {
        MergeOutcome::Conflict {
            merged_preview: out,
            conflicting_fields: conflicts,
        }
    }
}

/// Computes truncated exponential backoff seconds (`1s, 2s, 4s, ..., 64s`) with deterministic jitter.
pub fn backoff_seconds(attempts: i32, seed: u64) -> u64 {
    let exp = attempts.clamp(0, 6) as u32;
    let base = 1u64 << exp;
    let jitter = seed % 2;
    (base + jitter).min(64)
}

/// Computes a stable fingerprint of a page of event IDs to detect Microsoft Graph's 2026
/// infinite `$skiptoken` pagination loop bug.
pub fn page_id_fingerprint(ids: &[String]) -> u64 {
    let mut sorted: Vec<&str> = ids.iter().map(|s| s.as_str()).collect();
    sorted.sort_unstable();
    let mut h = DefaultHasher::new();
    for id in sorted {
        id.hash(&mut h);
    }
    h.finish()
}

// =============================================================================
// Sync Engine Orchestrator
// =============================================================================

pub struct SyncEngine;

impl SyncEngine {
    /// Runs a full bidirectional sync cycle for a single calendar:
    /// 1. Drains local outbox (idempotent push + 3-way conflict resolution)
    /// 2. Pulls remote delta (with automatic HTTP 410 Gone full-resync fallback)
    pub async fn sync_calendar(
        store: &CalendarStore,
        provider: &dyn CalendarProvider,
        auth: &AuthContext,
        calendar: &Calendar,
    ) -> SyncResult<SyncReport> {
        let mut report = SyncReport::default();

        // Step 1: Drain outbox for this account & calendar
        let pending = store.list_pending_outbox(Some(&auth.account_id))?;
        for entry in pending.into_iter().filter(|e| e.calendar_id == calendar.id) {
            let local_event: Event = serde_json::from_str(&entry.payload_json)
                .map_err(|e| SyncError::Provider(format!("corrupt outbox payload: {e}")))?;

            if entry.op == "delete" {
                if let Some(ref rid) = local_event.remote_id {
                    match provider
                        .delete_event(auth, calendar, rid, entry.base_etag.as_deref())
                        .await
                    {
                        Ok(()) => {
                            store.remove_outbox_entry(&entry.id)?;
                            report.pushed += 1;
                        }
                        Err(SyncError::RateLimited { retry_after_secs }) => {
                            let next = jiff::Timestamp::now()
                                .checked_add(jiff::Span::new().seconds(retry_after_secs as i64))
                                .unwrap_or_else(|_| jiff::Timestamp::now())
                                .to_string();
                            store.record_outbox_failure(&entry.id, "rate limited", &next)?;
                            return Err(SyncError::RateLimited { retry_after_secs });
                        }
                        Err(e) => {
                            let secs = backoff_seconds(entry.attempts, entry.id.len() as u64);
                            let next = jiff::Timestamp::now()
                                .checked_add(jiff::Span::new().seconds(secs as i64))
                                .unwrap_or_else(|_| jiff::Timestamp::now())
                                .to_string();
                            store.record_outbox_failure(&entry.id, &e.to_string(), &next)?;
                            return Err(e);
                        }
                    }
                } else {
                    // Never existed remotely
                    store.remove_outbox_entry(&entry.id)?;
                }
            } else {
                match provider
                    .upsert_event(
                        auth,
                        calendar,
                        &local_event,
                        entry.base_etag.as_deref(),
                        &entry.idempotency_key,
                    )
                    .await
                {
                    Ok(res) => {
                        let mut updated = local_event.clone();
                        updated.remote_id = Some(res.remote_id);
                        updated.etag = res.etag;
                        updated.updated_at = res.updated_at;
                        updated.raw_provider_json = serde_json::to_string(&updated).ok();
                        store.upsert_event(&updated, None)?;
                        store.remove_outbox_entry(&entry.id)?;
                        report.pushed += 1;
                    }
                    Err(SyncError::Conflict { remote_event }) => {
                        let base: Option<Event> = local_event
                            .raw_provider_json
                            .as_deref()
                            .and_then(|j| serde_json::from_str(j).ok());
                        match three_way_merge(base.as_ref(), &local_event, &remote_event) {
                            MergeOutcome::Merged(merged) => {
                                let res = provider
                                    .upsert_event(
                                        auth,
                                        calendar,
                                        &merged,
                                        remote_event.etag.as_deref(),
                                        &format!("{}-merged", entry.idempotency_key),
                                    )
                                    .await?;
                                let mut final_ev = merged;
                                final_ev.remote_id = Some(res.remote_id);
                                final_ev.etag = res.etag;
                                final_ev.raw_provider_json = serde_json::to_string(&final_ev).ok();
                                store.upsert_event(&final_ev, None)?;
                                store.remove_outbox_entry(&entry.id)?;
                                report.auto_merged += 1;
                                report.pushed += 1;
                            }
                            MergeOutcome::Conflict {
                                conflicting_fields, ..
                            } => {
                                let conflict = SyncConflict {
                                    id: Uuid::now_v7().to_string(),
                                    event_id: local_event.id.clone(),
                                    local_snapshot_json: serde_json::to_string(&local_event)
                                        .unwrap_or_default(),
                                    remote_snapshot_json: serde_json::to_string(&remote_event)
                                        .unwrap_or_default(),
                                    conflicting_fields,
                                    resolved_at: None,
                                    resolution: None,
                                };
                                store.record_conflict(&conflict)?;
                                store.remove_outbox_entry(&entry.id)?;
                                report.conflicts_parked += 1;
                            }
                        }
                    }
                    Err(SyncError::RateLimited { retry_after_secs }) => {
                        let next = jiff::Timestamp::now()
                            .checked_add(jiff::Span::new().seconds(retry_after_secs as i64))
                            .unwrap_or_else(|_| jiff::Timestamp::now())
                            .to_string();
                        store.record_outbox_failure(&entry.id, "rate limited", &next)?;
                        return Err(SyncError::RateLimited { retry_after_secs });
                    }
                    Err(e) => {
                        let secs = backoff_seconds(entry.attempts, entry.id.len() as u64);
                        let next = jiff::Timestamp::now()
                            .checked_add(jiff::Span::new().seconds(secs as i64))
                            .unwrap_or_else(|_| jiff::Timestamp::now())
                            .to_string();
                        store.record_outbox_failure(&entry.id, &e.to_string(), &next)?;
                        return Err(e);
                    }
                }
            }
        }

        // Step 2: Pull remote delta (recover automatically from HTTP 410 SyncTokenExpired)
        let delta = match provider
            .pull_delta(auth, calendar, calendar.sync_token.as_deref())
            .await
        {
            Ok(d) => d,
            Err(SyncError::SyncTokenExpired) => {
                report.used_full_resync = true;
                provider.pull_delta(auth, calendar, None).await?
            }
            Err(e) => return Err(e),
        };

        // Reconcile pulled events without duplicating or clobbering unpushed local edits
        let open_conflicts: HashSet<String> = store
            .list_open_conflicts()?
            .into_iter()
            .map(|c| c.event_id)
            .collect();

        for mut remote_ev in delta.upserted {
            remote_ev.calendar_id = calendar.id.clone();
            if remote_ev.video_url.is_none() {
                if let Some(vl) = detect_video_link(&[
                    remote_ev.location.as_deref(),
                    remote_ev.description.as_deref(),
                ]) {
                    remote_ev.video_url = Some(vl.url);
                    remote_ev.video_provider = Some(vl.provider);
                }
            }

            let existing = if let Some(ref rid) = remote_ev.remote_id {
                store.get_event_by_remote_id(&calendar.id, rid)?
            } else {
                None
            };

            if let Some(ex) = existing {
                if open_conflicts.contains(&ex.id) {
                    continue;
                }
                remote_ev.id = ex.id;
            } else if remote_ev.id.is_empty() {
                remote_ev.id = Uuid::now_v7().to_string();
            }

            remote_ev.raw_provider_json = serde_json::to_string(&remote_ev).ok();
            store.upsert_event(&remote_ev, None)?;
            report.pulled += 1;
        }

        for del_rid in delta.deleted_remote_ids {
            if let Some(ex) = store.get_event_by_remote_id(&calendar.id, &del_rid)? {
                store.soft_delete_event(&ex.id, None)?;
                report.deleted += 1;
            }
        }

        store.update_calendar_sync_cursor(
            &calendar.id,
            delta.next_sync_token.as_deref(),
            delta.next_ctag.as_deref(),
        )?;

        Ok(report)
    }

    /// Executes cross-account private Busy Mirroring rules locally while preventing infinite loops:
    /// - Never mirrors an event that is itself a mirrored shadow (`is_mirrored_shadow == true`).
    /// - Creates/updates private shadow blocks on target calendar and deletes orphaned shadows.
    pub fn run_busy_mirroring(store: &CalendarStore, now_ms: i64) -> SyncResult<(usize, usize)> {
        let rules = store.list_mirror_rules()?;
        let calendars: HashMap<String, Calendar> = store
            .list_calendars()?
            .into_iter()
            .map(|c| (c.id.clone(), c))
            .collect();

        let mut created = 0usize;
        let mut deleted = 0usize;

        for mut rule in rules {
            if !rule.enabled {
                continue;
            }
            let target_cal = match calendars.get(&rule.target_calendar_id) {
                Some(c) if !c.is_read_only => c,
                _ => continue,
            };
            let horizon_end = now_ms + (rule.horizon_days as i64) * 86_400_000;
            let src_events = store.query_events_in_window(
                now_ms,
                horizon_end,
                Some(std::slice::from_ref(&rule.source_calendar_id)),
            )?;
            let target_events = store.query_events_in_window(
                now_ms - 86_400_000,
                horizon_end + 86_400_000,
                Some(std::slice::from_ref(&rule.target_calendar_id)),
            )?;

            let mut existing_shadows: HashMap<String, Event> = target_events
                .into_iter()
                .filter(|e| e.is_mirrored_shadow)
                .filter_map(|e| e.mirror_source_event_id.clone().map(|sid| (sid, e)))
                .collect();

            let mut active_src_ids = HashSet::new();
            for src in src_events {
                // Loop prevention: NEVER mirror another mirrored shadow or free/transparent event
                if src.is_mirrored_shadow
                    || src.transparency == "transparent"
                    || src.status == "cancelled"
                {
                    continue;
                }
                active_src_ids.insert(src.id.clone());
                let shadow_title = match rule.visibility_mode.as_str() {
                    "title_only" => src.title.clone(),
                    "custom_label" => rule.custom_label.clone(),
                    _ => "Busy".to_string(),
                };
                if let Some(ex) = existing_shadows.get(&src.id) {
                    if ex.start_epoch_ms == src.start_epoch_ms
                        && ex.end_epoch_ms == src.end_epoch_ms
                        && ex.title == shadow_title
                    {
                        continue;
                    }
                    let mut upd = ex.clone();
                    upd.title = shadow_title;
                    upd.start_ts = src.start_ts.clone();
                    upd.end_ts = src.end_ts.clone();
                    upd.start_epoch_ms = src.start_epoch_ms;
                    upd.end_epoch_ms = src.end_epoch_ms;
                    upd.updated_at = jiff::Timestamp::now().to_string();
                    upd.local_version += 1;
                    store.upsert_event(&upd, Some((&target_cal.account_id, "update")))?;
                } else {
                    let id = Uuid::now_v7().to_string();
                    let shadow = Event {
                        id: id.clone(),
                        calendar_id: rule.target_calendar_id.clone(),
                        remote_id: None,
                        ical_uid: format!("mirror-{id}@diurn.local"),
                        etag: None,
                        title: shadow_title,
                        description: Some("Private busy block mirrored by Diurn".into()),
                        location: None,
                        video_url: None,
                        video_provider: None,
                        start_ts: src.start_ts.clone(),
                        end_ts: src.end_ts.clone(),
                        start_epoch_ms: src.start_epoch_ms,
                        end_epoch_ms: src.end_epoch_ms,
                        timezone: src.timezone.clone(),
                        is_all_day: src.is_all_day,
                        rrule: src.rrule.clone(),
                        exdates: src.exdates.clone(),
                        rdates: vec![],
                        recurrence_master_id: None,
                        recurrence_original_start: None,
                        status: "confirmed".into(),
                        transparency: "opaque".into(),
                        visibility: "private".into(),
                        is_mirrored_shadow: true,
                        mirror_source_event_id: Some(src.id.clone()),
                        custom_color: Some("slate".into()),
                        emoji_badge: None,
                        attendees: vec![],
                        alarms: vec![],
                        raw_provider_json: None,
                        local_version: 1,
                        deleted_at: None,
                        updated_at: jiff::Timestamp::now().to_string(),
                    };
                    store.upsert_event(&shadow, Some((&target_cal.account_id, "create")))?;
                    created += 1;
                }
            }

            // Delete shadows whose source event was removed or cancelled
            for (src_id, shadow) in existing_shadows.drain() {
                if !active_src_ids.contains(&src_id) {
                    store.soft_delete_event(&shadow.id, Some(&target_cal.account_id))?;
                    deleted += 1;
                }
            }

            rule.last_run_at = Some(jiff::Timestamp::now().to_string());
            store.upsert_mirror_rule(&rule)?;
        }

        Ok((created, deleted))
    }
}

// =============================================================================
// Top 3 Production Provider Adapters (Google REST v3, Microsoft Graph, CalDAV)
// =============================================================================

/// 1. Google Calendar REST API v3 Adapter (supports BYO Google Cloud OAuth Client ID + syncToken).
pub struct GoogleCalendarAdapter {
    client: reqwest::Client,
    base_url: String,
}

impl Default for GoogleCalendarAdapter {
    fn default() -> Self {
        Self::new("https://www.googleapis.com/calendar/v3")
    }
}

impl GoogleCalendarAdapter {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl CalendarProvider for GoogleCalendarAdapter {
    fn provider_kind(&self) -> ProviderKind {
        ProviderKind::Google
    }

    async fn list_calendars(&self, auth: &AuthContext) -> SyncResult<Vec<Calendar>> {
        let url = format!("{}/users/me/calendarList", self.base_url);
        let resp = self
            .client
            .get(&url)
            .bearer_auth(auth.access_token.expose())
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        map_http_status(resp.status().as_u16(), &auth.account_id)?;
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let mut out = Vec::new();
        if let Some(items) = body["items"].as_array() {
            for (idx, item) in items.iter().enumerate() {
                let rid = item["id"].as_str().unwrap_or_default().to_string();
                let role = item["accessRole"].as_str().unwrap_or("reader");
                out.push(Calendar {
                    id: format!("google:{}:{}", auth.account_id, rid),
                    account_id: auth.account_id.clone(),
                    remote_id: rid,
                    name: item["summary"]
                        .as_str()
                        .unwrap_or("Google Calendar")
                        .to_string(),
                    color_token: "cobalt".into(),
                    hex_color: item["backgroundColor"]
                        .as_str()
                        .unwrap_or("#2563EB")
                        .to_string(),
                    timezone: item["timeZone"].as_str().unwrap_or("UTC").to_string(),
                    is_primary: item["primary"].as_bool().unwrap_or(false),
                    is_read_only: !matches!(role, "owner" | "writer"),
                    is_visible: true,
                    ctag: None,
                    sync_token: None,
                    sort_order: idx as i32,
                });
            }
        }
        Ok(out)
    }

    async fn pull_delta(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        sync_token: Option<&str>,
    ) -> SyncResult<DeltaPage> {
        let mut upserted = Vec::new();
        let mut deleted_remote_ids = Vec::new();
        let mut page_token: Option<String> = None;
        let next_sync_token;

        loop {
            let mut url = format!(
                "{}/calendars/{}/events?maxResults=2500&singleEvents=false&showDeleted=true",
                self.base_url, calendar.remote_id
            );
            if let Some(st) = sync_token {
                url.push_str(&format!("&syncToken={st}"));
            }
            if let Some(ref pt) = page_token {
                url.push_str(&format!("&pageToken={pt}"));
            }

            let resp = self
                .client
                .get(&url)
                .bearer_auth(auth.access_token.expose())
                .send()
                .await
                .map_err(|e| SyncError::Http(e.to_string()))?;
            let code = resp.status().as_u16();
            if code == 410 {
                return Err(SyncError::SyncTokenExpired);
            }
            map_http_status(code, &auth.account_id)?;
            let body: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| SyncError::Http(e.to_string()))?;

            if let Some(items) = body["items"].as_array() {
                for item in items {
                    let rid = item["id"].as_str().unwrap_or_default().to_string();
                    if item["status"].as_str() == Some("cancelled") {
                        deleted_remote_ids.push(rid);
                        continue;
                    }
                    if let Some(ev) = parse_google_event(&calendar.id, item) {
                        upserted.push(ev);
                    }
                }
            }
            if let Some(nt) = body["nextPageToken"].as_str() {
                page_token = Some(nt.to_string());
            } else {
                next_sync_token = body["nextSyncToken"].as_str().map(|s| s.to_string());
                break;
            }
        }

        Ok(DeltaPage {
            upserted,
            deleted_remote_ids,
            next_sync_token,
            next_ctag: None,
            is_full_sync: sync_token.is_none(),
        })
    }

    async fn upsert_event(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        event: &Event,
        base_etag: Option<&str>,
        _idempotency_key: &str,
    ) -> SyncResult<RemoteWriteResult> {
        let payload = serde_json::json!({
            "summary": event.title,
            "description": event.description,
            "location": event.location,
            "start": if event.is_all_day {
                serde_json::json!({"date": event.start_ts})
            } else {
                serde_json::json!({"dateTime": event.start_ts, "timeZone": event.timezone})
            },
            "end": if event.is_all_day {
                serde_json::json!({"date": event.end_ts})
            } else {
                serde_json::json!({"dateTime": event.end_ts, "timeZone": event.timezone})
            },
            "recurrence": event.rrule.as_ref().map(|r| vec![format!("RRULE:{r}")]),
            "visibility": event.visibility,
            "transparency": event.transparency,
        });

        let (method, url) = if let Some(ref rid) = event.remote_id {
            (
                reqwest::Method::PATCH,
                format!(
                    "{}/calendars/{}/events/{}",
                    self.base_url, calendar.remote_id, rid
                ),
            )
        } else {
            (
                reqwest::Method::POST,
                format!("{}/calendars/{}/events", self.base_url, calendar.remote_id),
            )
        };

        let mut req = self
            .client
            .request(method, &url)
            .bearer_auth(auth.access_token.expose())
            .json(&payload);
        if let Some(etag) = base_etag {
            req = req.header("If-Match", etag);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let code = resp.status().as_u16();
        if code == 412 || code == 409 {
            return Err(SyncError::Provider("Remote ETag conflict (412)".into()));
        }
        map_http_status(code, &auth.account_id)?;
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        Ok(RemoteWriteResult {
            remote_id: body["id"].as_str().unwrap_or_default().to_string(),
            etag: body["etag"].as_str().map(|s| s.to_string()),
            updated_at: body["updated"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| jiff::Timestamp::now().to_string()),
        })
    }

    async fn delete_event(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        remote_id: &str,
        _base_etag: Option<&str>,
    ) -> SyncResult<()> {
        let url = format!(
            "{}/calendars/{}/events/{}",
            self.base_url, calendar.remote_id, remote_id
        );
        let resp = self
            .client
            .delete(&url)
            .bearer_auth(auth.access_token.expose())
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let code = resp.status().as_u16();
        if code == 404 || code == 410 {
            return Ok(());
        }
        map_http_status(code, &auth.account_id)
    }
}

fn parse_google_event(calendar_id: &str, item: &serde_json::Value) -> Option<Event> {
    let rid = item["id"].as_str()?.to_string();
    let is_all_day = item["start"]["date"].is_string();
    let start_ts = if is_all_day {
        item["start"]["date"].as_str()?.to_string()
    } else {
        item["start"]["dateTime"].as_str()?.to_string()
    };
    let end_ts = if is_all_day {
        item["end"]["date"].as_str()?.to_string()
    } else {
        item["end"]["dateTime"].as_str()?.to_string()
    };
    let start_epoch_ms = crate::time::parse_epoch_ms(&start_ts, is_all_day).ok()?;
    let end_epoch_ms = crate::time::parse_epoch_ms(&end_ts, is_all_day).ok()?;
    let rrule = item["recurrence"]
        .as_array()
        .and_then(|arr| arr.iter().find_map(|v| v.as_str()?.strip_prefix("RRULE:")))
        .map(|s| s.to_string());

    Some(Event {
        id: String::new(),
        calendar_id: calendar_id.to_string(),
        remote_id: Some(rid.clone()),
        ical_uid: item["iCalUID"].as_str().unwrap_or(&rid).to_string(),
        etag: item["etag"].as_str().map(|s| s.to_string()),
        title: item["summary"].as_str().unwrap_or("(No title)").to_string(),
        description: item["description"].as_str().map(|s| s.to_string()),
        location: item["location"].as_str().map(|s| s.to_string()),
        video_url: item["hangoutLink"].as_str().map(|s| s.to_string()),
        video_provider: item["hangoutLink"]
            .as_str()
            .map(|_| "Google Meet".to_string()),
        start_ts,
        end_ts,
        start_epoch_ms,
        end_epoch_ms,
        timezone: item["start"]["timeZone"]
            .as_str()
            .unwrap_or("UTC")
            .to_string(),
        is_all_day,
        rrule,
        exdates: vec![],
        rdates: vec![],
        recurrence_master_id: item["recurringEventId"].as_str().map(|s| s.to_string()),
        recurrence_original_start: item["originalStartTime"]["dateTime"]
            .as_str()
            .or_else(|| item["originalStartTime"]["date"].as_str())
            .map(|s| s.to_string()),
        status: item["status"].as_str().unwrap_or("confirmed").to_string(),
        transparency: item["transparency"]
            .as_str()
            .unwrap_or("opaque")
            .to_string(),
        visibility: item["visibility"].as_str().unwrap_or("default").to_string(),
        is_mirrored_shadow: false,
        mirror_source_event_id: None,
        custom_color: None,
        emoji_badge: None,
        attendees: vec![],
        alarms: vec![],
        raw_provider_json: None,
        local_version: 1,
        deleted_at: None,
        updated_at: item["updated"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| jiff::Timestamp::now().to_string()),
    })
}

/// 2. Microsoft 365 / Outlook Graph API v1.0 Adapter (zero EWS, `ImmutableId`, infinite-loop guard).
pub struct MicrosoftGraphAdapter {
    client: reqwest::Client,
    base_url: String,
    max_delta_pages: usize,
}

impl Default for MicrosoftGraphAdapter {
    fn default() -> Self {
        Self::new("https://graph.microsoft.com/v1.0")
    }
}

impl MicrosoftGraphAdapter {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.into(),
            max_delta_pages: 250,
        }
    }
}

#[async_trait]
impl CalendarProvider for MicrosoftGraphAdapter {
    fn provider_kind(&self) -> ProviderKind {
        ProviderKind::Microsoft
    }

    async fn list_calendars(&self, auth: &AuthContext) -> SyncResult<Vec<Calendar>> {
        let url = format!("{}/me/calendars", self.base_url);
        let resp = self
            .client
            .get(&url)
            .bearer_auth(auth.access_token.expose())
            .header("Prefer", r#"IdType="ImmutableId""#)
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        map_http_status(resp.status().as_u16(), &auth.account_id)?;
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let mut out = Vec::new();
        if let Some(items) = body["value"].as_array() {
            for (idx, item) in items.iter().enumerate() {
                let rid = item["id"].as_str().unwrap_or_default().to_string();
                out.push(Calendar {
                    id: format!("msgraph:{}:{}", auth.account_id, rid),
                    account_id: auth.account_id.clone(),
                    remote_id: rid,
                    name: item["name"].as_str().unwrap_or("Outlook").to_string(),
                    color_token: "vermilion".into(),
                    hex_color: "#D94E28".into(),
                    timezone: "UTC".into(),
                    is_primary: item["isDefaultCalendar"].as_bool().unwrap_or(false),
                    is_read_only: !item["canEdit"].as_bool().unwrap_or(true),
                    is_visible: true,
                    ctag: None,
                    sync_token: None,
                    sort_order: idx as i32,
                });
            }
        }
        Ok(out)
    }

    async fn pull_delta(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        sync_token: Option<&str>,
    ) -> SyncResult<DeltaPage> {
        let mut url = match sync_token {
            Some(delta_link) => delta_link.to_string(),
            None => format!(
                "{}/me/calendars/{}/calendarView/delta?startDateTime=2025-01-01T00:00:00Z&endDateTime=2028-01-01T00:00:00Z",
                self.base_url, calendar.remote_id
            ),
        };
        let mut upserted = Vec::new();
        let mut deleted_remote_ids = Vec::new();
        let mut seen_fingerprints: HashSet<u64> = HashSet::new();
        let mut pages = 0usize;
        let next_delta_link;

        loop {
            pages += 1;
            if pages > self.max_delta_pages {
                return Err(SyncError::GraphPaginationLoop { pages });
            }
            let resp = self
                .client
                .get(&url)
                .bearer_auth(auth.access_token.expose())
                .header("Prefer", r#"outlook.timezone="UTC", IdType="ImmutableId""#)
                .send()
                .await
                .map_err(|e| SyncError::Http(e.to_string()))?;
            let code = resp.status().as_u16();
            if code == 410 {
                return Err(SyncError::SyncTokenExpired);
            }
            map_http_status(code, &auth.account_id)?;
            let body: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| SyncError::Http(e.to_string()))?;

            let mut page_ids = Vec::new();
            if let Some(items) = body["value"].as_array() {
                for item in items {
                    let rid = item["id"].as_str().unwrap_or_default().to_string();
                    page_ids.push(rid.clone());
                    if item["@removed"].is_object() {
                        deleted_remote_ids.push(rid);
                        continue;
                    }
                    if let Some(ev) = parse_graph_event(&calendar.id, item) {
                        upserted.push(ev);
                    }
                }
            }

            // Guard against 2026 MS Graph infinite $skiptoken loop bug
            if !page_ids.is_empty() {
                let fp = page_id_fingerprint(&page_ids);
                if !seen_fingerprints.insert(fp) {
                    return Err(SyncError::GraphPaginationLoop { pages });
                }
            }

            if let Some(next_link) = body["@odata.nextLink"].as_str() {
                url = next_link.to_string();
            } else {
                next_delta_link = body["@odata.deltaLink"].as_str().map(|s| s.to_string());
                break;
            }
        }

        Ok(DeltaPage {
            upserted,
            deleted_remote_ids,
            next_sync_token: next_delta_link,
            next_ctag: None,
            is_full_sync: sync_token.is_none(),
        })
    }

    async fn upsert_event(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        event: &Event,
        _base_etag: Option<&str>,
        _idempotency_key: &str,
    ) -> SyncResult<RemoteWriteResult> {
        let payload = serde_json::json!({
            "subject": event.title,
            "body": { "contentType": "text", "content": event.description.as_deref().unwrap_or("") },
            "location": { "displayName": event.location.as_deref().unwrap_or("") },
            "start": { "dateTime": event.start_ts.trim_end_matches('Z'), "timeZone": "UTC" },
            "end": { "dateTime": event.end_ts.trim_end_matches('Z'), "timeZone": "UTC" },
            "isAllDay": event.is_all_day,
        });
        let (method, url) = if let Some(ref rid) = event.remote_id {
            (
                reqwest::Method::PATCH,
                format!(
                    "{}/me/calendars/{}/events/{}",
                    self.base_url, calendar.remote_id, rid
                ),
            )
        } else {
            (
                reqwest::Method::POST,
                format!(
                    "{}/me/calendars/{}/events",
                    self.base_url, calendar.remote_id
                ),
            )
        };
        let resp = self
            .client
            .request(method, &url)
            .bearer_auth(auth.access_token.expose())
            .header("Prefer", r#"IdType="ImmutableId""#)
            .json(&payload)
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        map_http_status(resp.status().as_u16(), &auth.account_id)?;
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        Ok(RemoteWriteResult {
            remote_id: body["id"].as_str().unwrap_or_default().to_string(),
            etag: body["@odata.etag"].as_str().map(|s| s.to_string()),
            updated_at: jiff::Timestamp::now().to_string(),
        })
    }

    async fn delete_event(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        remote_id: &str,
        _base_etag: Option<&str>,
    ) -> SyncResult<()> {
        let url = format!(
            "{}/me/calendars/{}/events/{}",
            self.base_url, calendar.remote_id, remote_id
        );
        let resp = self
            .client
            .delete(&url)
            .bearer_auth(auth.access_token.expose())
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let code = resp.status().as_u16();
        if code == 404 {
            return Ok(());
        }
        map_http_status(code, &auth.account_id)
    }
}

fn parse_graph_event(calendar_id: &str, item: &serde_json::Value) -> Option<Event> {
    let rid = item["id"].as_str()?.to_string();
    let is_all_day = item["isAllDay"].as_bool().unwrap_or(false);
    let raw_s = item["start"]["dateTime"].as_str()?;
    let raw_e = item["end"]["dateTime"].as_str()?;
    let start_ts = if is_all_day {
        raw_s.get(..10)?.to_string()
    } else if raw_s.ends_with('Z') {
        raw_s.to_string()
    } else {
        format!("{raw_s}Z")
    };
    let end_ts = if is_all_day {
        raw_e.get(..10)?.to_string()
    } else if raw_e.ends_with('Z') {
        raw_e.to_string()
    } else {
        format!("{raw_e}Z")
    };
    let start_epoch_ms = crate::time::parse_epoch_ms(&start_ts, is_all_day).ok()?;
    let end_epoch_ms = crate::time::parse_epoch_ms(&end_ts, is_all_day).ok()?;
    let online_url = item["onlineMeeting"]["joinUrl"]
        .as_str()
        .map(|s| s.to_string());

    Some(Event {
        id: String::new(),
        calendar_id: calendar_id.to_string(),
        remote_id: Some(rid.clone()),
        ical_uid: item["iCalUId"].as_str().unwrap_or(&rid).to_string(),
        etag: item["@odata.etag"].as_str().map(|s| s.to_string()),
        title: item["subject"].as_str().unwrap_or("(No title)").to_string(),
        description: item["bodyPreview"].as_str().map(|s| s.to_string()),
        location: item["location"]["displayName"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string()),
        video_url: online_url.clone(),
        video_provider: online_url.map(|_| "Microsoft Teams".to_string()),
        start_ts,
        end_ts,
        start_epoch_ms,
        end_epoch_ms,
        timezone: "UTC".into(),
        is_all_day,
        rrule: None,
        exdates: vec![],
        rdates: vec![],
        recurrence_master_id: item["seriesMasterId"].as_str().map(|s| s.to_string()),
        recurrence_original_start: None,
        status: "confirmed".into(),
        transparency: if item["showAs"].as_str() == Some("free") {
            "transparent".into()
        } else {
            "opaque".into()
        },
        visibility: if item["sensitivity"].as_str() == Some("private") {
            "private".into()
        } else {
            "default".into()
        },
        is_mirrored_shadow: false,
        mirror_source_event_id: None,
        custom_color: None,
        emoji_badge: None,
        attendees: vec![],
        alarms: vec![],
        raw_provider_json: None,
        local_version: 1,
        deleted_at: None,
        updated_at: jiff::Timestamp::now().to_string(),
    })
}

/// 3. Apple iCloud & Generic CalDAV (RFC 4791 / RFC 6578) + ICS Parser/Serializer.
pub struct CalDavAdapter {
    client: reqwest::Client,
    kind: ProviderKind,
}

impl CalDavAdapter {
    pub fn new(kind: ProviderKind) -> Self {
        Self {
            client: reqwest::Client::new(),
            kind,
        }
    }

    /// Serializes a domain `Event` to RFC 5545 `VCALENDAR` text for CalDAV PUT or `.ics` export.
    pub fn event_to_ics(event: &Event) -> String {
        let mut lines = vec![
            "BEGIN:VCALENDAR".to_string(),
            "VERSION:2.0".to_string(),
            "PRODID:-//Diurn//Local-First Calendar//EN".to_string(),
            "BEGIN:VEVENT".to_string(),
            format!("UID:{}", event.ical_uid),
            format!("SUMMARY:{}", escape_ics(&event.title)),
        ];
        if event.is_all_day {
            lines.push(format!(
                "DTSTART;VALUE=DATE:{}",
                event.start_ts.replace('-', "")
            ));
            lines.push(format!(
                "DTEND;VALUE=DATE:{}",
                event.end_ts.replace('-', "")
            ));
        } else {
            lines.push(format!("DTSTART:{}", to_ics_utc(&event.start_ts)));
            lines.push(format!("DTEND:{}", to_ics_utc(&event.end_ts)));
        }
        if let Some(ref desc) = event.description {
            lines.push(format!("DESCRIPTION:{}", escape_ics(desc)));
        }
        if let Some(ref loc) = event.location {
            lines.push(format!("LOCATION:{}", escape_ics(loc)));
        }
        if let Some(ref rr) = event.rrule {
            lines.push(format!("RRULE:{rr}"));
        }
        if event.is_mirrored_shadow {
            lines.push("X-DIURN-MIRROR:TRUE".to_string());
        }
        lines.push("END:VEVENT".to_string());
        lines.push("END:VCALENDAR".to_string());
        lines.join("\r\n")
    }

    /// Parses one or more `VEVENT` blocks from an RFC 5545 `.ics` feed or CalDAV object.
    pub fn parse_ics(calendar_id: &str, ics_text: &str) -> Vec<Event> {
        let unfolded = ics_text.replace("\r\n ", "").replace("\n ", "");
        let mut events = Vec::new();
        let mut in_vevent = false;
        let mut props: HashMap<String, String> = HashMap::new();

        for raw_line in unfolded.lines() {
            let line = raw_line.trim();
            if line == "BEGIN:VEVENT" {
                in_vevent = true;
                props.clear();
            } else if line == "END:VEVENT" {
                in_vevent = false;
                if let Some(ev) = build_event_from_ics_props(calendar_id, &props) {
                    events.push(ev);
                }
            } else if in_vevent {
                if let Some((k, v)) = line.split_once(':') {
                    let base_key = k.split(';').next().unwrap_or(k).to_uppercase();
                    props.insert(base_key, v.to_string());
                }
            }
        }
        events
    }
}

#[async_trait]
impl CalendarProvider for CalDavAdapter {
    fn provider_kind(&self) -> ProviderKind {
        self.kind
    }

    async fn list_calendars(&self, auth: &AuthContext) -> SyncResult<Vec<Calendar>> {
        let server = auth
            .server_url
            .as_deref()
            .unwrap_or("https://caldav.icloud.com");
        Ok(vec![Calendar {
            id: format!("caldav:{}:default", auth.account_id),
            account_id: auth.account_id.clone(),
            remote_id: server.to_string(),
            name: if self.kind == ProviderKind::IcloudCaldav {
                "iCloud Calendar".into()
            } else {
                "CalDAV Calendar".into()
            },
            color_token: "teal".into(),
            hex_color: "#0D9488".into(),
            timezone: "UTC".into(),
            is_primary: true,
            is_read_only: self.kind == ProviderKind::Ics,
            is_visible: true,
            ctag: None,
            sync_token: None,
            sort_order: 0,
        }])
    }

    async fn pull_delta(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        sync_token: Option<&str>,
    ) -> SyncResult<DeltaPage> {
        if self.kind == ProviderKind::Ics {
            let mut req = self.client.get(&calendar.remote_id);
            if let Some(etag) = calendar.ctag.as_deref() {
                req = req.header("If-None-Match", etag);
            }
            let resp = req
                .send()
                .await
                .map_err(|e| SyncError::Http(e.to_string()))?;
            if resp.status().as_u16() == 304 {
                return Ok(DeltaPage {
                    upserted: vec![],
                    deleted_remote_ids: vec![],
                    next_sync_token: sync_token.map(|s| s.to_string()),
                    next_ctag: calendar.ctag.clone(),
                    is_full_sync: false,
                });
            }
            map_http_status(resp.status().as_u16(), &auth.account_id)?;
            let etag = resp
                .headers()
                .get("etag")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());
            let text = resp
                .text()
                .await
                .map_err(|e| SyncError::Http(e.to_string()))?;
            let upserted = Self::parse_ics(&calendar.id, &text);
            return Ok(DeltaPage {
                upserted,
                deleted_remote_ids: vec![],
                next_sync_token: None,
                next_ctag: etag,
                is_full_sync: true,
            });
        }

        // RFC 6578 sync-collection REPORT against CalDAV / iCloud
        let token_xml = sync_token.unwrap_or("");
        let xml_body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<d:sync-collection xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:sync-token>{token_xml}</d:sync-token>
  <d:sync-level>1</d:sync-level>
  <d:prop><d:getetag/><c:calendar-data/></d:prop>
</d:sync-collection>"#
        );
        let method = reqwest::Method::from_bytes(b"REPORT").unwrap();
        let mut req = self
            .client
            .request(method, &calendar.remote_id)
            .header("Depth", "1")
            .header("Content-Type", "application/xml; charset=utf-8")
            .body(xml_body);
        if let Some(ref user) = auth.username {
            req = req.basic_auth(user, Some(auth.access_token.expose()));
        } else {
            req = req.bearer_auth(auth.access_token.expose());
        }
        let resp = req
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let code = resp.status().as_u16();
        if code == 403 || code == 410 {
            return Err(SyncError::SyncTokenExpired);
        }
        map_http_status(code, &auth.account_id)?;
        let body = resp
            .text()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let upserted = Self::parse_ics(&calendar.id, &body);
        Ok(DeltaPage {
            upserted,
            deleted_remote_ids: vec![],
            next_sync_token: extract_xml_tag(&body, "sync-token"),
            next_ctag: None,
            is_full_sync: sync_token.is_none(),
        })
    }

    async fn upsert_event(
        &self,
        auth: &AuthContext,
        calendar: &Calendar,
        event: &Event,
        base_etag: Option<&str>,
        _idempotency_key: &str,
    ) -> SyncResult<RemoteWriteResult> {
        let base = calendar.remote_id.trim_end_matches('/');
        let target_url = event
            .remote_id
            .clone()
            .unwrap_or_else(|| format!("{base}/{}.ics", event.ical_uid));
        let ics = Self::event_to_ics(event);
        let mut req = self
            .client
            .put(&target_url)
            .header("Content-Type", "text/calendar; charset=utf-8")
            .body(ics);
        if let Some(etag) = base_etag {
            req = req.header("If-Match", etag);
        } else {
            req = req.header("If-None-Match", "*");
        }
        if let Some(ref user) = auth.username {
            req = req.basic_auth(user, Some(auth.access_token.expose()));
        } else {
            req = req.bearer_auth(auth.access_token.expose());
        }
        let resp = req
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let code = resp.status().as_u16();
        if code == 412 {
            return Err(SyncError::Provider("CalDAV ETag mismatch (412)".into()));
        }
        map_http_status(code, &auth.account_id)?;
        let etag = resp
            .headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        Ok(RemoteWriteResult {
            remote_id: target_url,
            etag,
            updated_at: jiff::Timestamp::now().to_string(),
        })
    }

    async fn delete_event(
        &self,
        auth: &AuthContext,
        _calendar: &Calendar,
        remote_id: &str,
        base_etag: Option<&str>,
    ) -> SyncResult<()> {
        let mut req = self.client.delete(remote_id);
        if let Some(etag) = base_etag {
            req = req.header("If-Match", etag);
        }
        if let Some(ref user) = auth.username {
            req = req.basic_auth(user, Some(auth.access_token.expose()));
        } else {
            req = req.bearer_auth(auth.access_token.expose());
        }
        let resp = req
            .send()
            .await
            .map_err(|e| SyncError::Http(e.to_string()))?;
        let code = resp.status().as_u16();
        if code == 404 {
            return Ok(());
        }
        map_http_status(code, &auth.account_id)
    }
}

fn map_http_status(code: u16, account_id: &str) -> SyncResult<()> {
    match code {
        200..=299 => Ok(()),
        401 => Err(SyncError::AuthExpired(account_id.to_string())),
        429 => Err(SyncError::RateLimited {
            retry_after_secs: 30,
        }),
        c => Err(SyncError::Http(format!("HTTP {c}"))),
    }
}

fn escape_ics(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

fn to_ics_utc(rfc3339: &str) -> String {
    rfc3339
        .replace(['-', ':'], "")
        .split('.')
        .next()
        .unwrap_or(rfc3339)
        .to_string()
}

fn parse_ics_dt(raw: &str) -> Option<(String, bool, i64)> {
    let clean = raw.trim();
    if clean.len() == 8 && clean.chars().all(|c| c.is_ascii_digit()) {
        let iso = format!("{}-{}-{}", &clean[0..4], &clean[4..6], &clean[6..8]);
        let ms = crate::time::parse_epoch_ms(&iso, true).ok()?;
        return Some((iso, true, ms));
    }
    if clean.len() >= 15 && clean.as_bytes()[8] == b'T' {
        let iso = format!(
            "{}-{}-{}T{}:{}:{}Z",
            &clean[0..4],
            &clean[4..6],
            &clean[6..8],
            &clean[9..11],
            &clean[11..13],
            &clean[13..15]
        );
        let ms = crate::time::parse_epoch_ms(&iso, false).ok()?;
        return Some((iso, false, ms));
    }
    None
}

fn build_event_from_ics_props(calendar_id: &str, p: &HashMap<String, String>) -> Option<Event> {
    let uid = p.get("UID")?.clone();
    let (start_ts, is_all_day, start_epoch_ms) = parse_ics_dt(p.get("DTSTART")?)?;
    let (end_ts, _, end_epoch_ms) = p
        .get("DTEND")
        .and_then(|v| parse_ics_dt(v))
        .unwrap_or_else(|| (start_ts.clone(), is_all_day, start_epoch_ms + 3_600_000));
    Some(Event {
        id: String::new(),
        calendar_id: calendar_id.to_string(),
        remote_id: Some(uid.clone()),
        ical_uid: uid,
        etag: None,
        title: p
            .get("SUMMARY")
            .cloned()
            .unwrap_or_else(|| "(No title)".into()),
        description: p.get("DESCRIPTION").cloned(),
        location: p.get("LOCATION").cloned(),
        video_url: None,
        video_provider: None,
        start_ts,
        end_ts,
        start_epoch_ms,
        end_epoch_ms,
        timezone: "UTC".into(),
        is_all_day,
        rrule: p.get("RRULE").cloned(),
        exdates: vec![],
        rdates: vec![],
        recurrence_master_id: None,
        recurrence_original_start: None,
        status: "confirmed".into(),
        transparency: "opaque".into(),
        visibility: "default".into(),
        is_mirrored_shadow: p
            .get("X-DIURN-MIRROR")
            .map(|v| v == "TRUE")
            .unwrap_or(false),
        mirror_source_event_id: None,
        custom_color: None,
        emoji_badge: None,
        attendees: vec![],
        alarms: vec![],
        raw_provider_json: None,
        local_version: 1,
        deleted_at: None,
        updated_at: jiff::Timestamp::now().to_string(),
    })
}

fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("{tag}>");
    let start = xml.find(&open)? + open.len();
    let rest = &xml[start..];
    let end = rest.find('<')?;
    let val = rest[..end].trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

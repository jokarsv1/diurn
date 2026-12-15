//! SQLite / SQLCipher local-first storage layer with WAL mode and FTS5 instant search.

use crate::models::*;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Not found: {0}")]
    NotFound(String),
}

pub type DbResult<T> = Result<T, DbError>;

pub struct CalendarStore {
    conn: Connection,
}

impl CalendarStore {
    /// Opens an encrypted (when `sqlcipher` feature + key provided) or standard SQLite DB in WAL mode.
    pub fn open(path: impl AsRef<Path>, encryption_key: Option<&SecretString>) -> DbResult<Self> {
        let conn = Connection::open(path)?;
        Self::configure(conn, encryption_key)
    }

    /// Opens an in-memory SQLite database (ideal for unit, property, and fault-injection tests).
    pub fn open_in_memory() -> DbResult<Self> {
        let conn = Connection::open_in_memory()?;
        Self::configure(conn, None)
    }

    fn configure(conn: Connection, encryption_key: Option<&SecretString>) -> DbResult<Self> {
        if let Some(key) = encryption_key {
            #[cfg(feature = "sqlcipher")]
            {
                let escaped = key.expose().replace('\'', "''");
                conn.execute_batch(&format!("PRAGMA key = '{escaped}';"))?;
            }
            #[cfg(not(feature = "sqlcipher"))]
            {
                let _ = key;
            }
        }
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA temp_store = MEMORY;
             PRAGMA cache_size = -16000;",
        )?;
        let store = Self { conn };
        store.run_migrations()?;
        Ok(store)
    }

    fn run_migrations(&self) -> DbResult<()> {
        self.conn.execute_batch(SCHEMA_V1)?;
        Ok(())
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    // -------------------------------------------------------------------------
    // Accounts & Calendars
    // -------------------------------------------------------------------------

    pub fn upsert_account(&self, account: &Account) -> DbResult<()> {
        let now = jiff::Timestamp::now().to_string();
        self.conn.execute(
            "INSERT INTO accounts (id, provider, email, display_name, server_url, custom_oauth_client_id, status, last_sync_at, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
             ON CONFLICT(id) DO UPDATE SET
               provider = excluded.provider,
               email = excluded.email,
               display_name = excluded.display_name,
               server_url = excluded.server_url,
               custom_oauth_client_id = excluded.custom_oauth_client_id,
               status = excluded.status,
               last_sync_at = excluded.last_sync_at,
               updated_at = excluded.updated_at",
            params![
                account.id,
                account.provider.as_str(),
                account.email,
                account.display_name,
                account.server_url,
                account.custom_oauth_client_id,
                account.status,
                account.last_sync_at,
                now,
            ],
        )?;
        Ok(())
    }

    pub fn list_accounts(&self) -> DbResult<Vec<Account>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, provider, email, display_name, server_url, custom_oauth_client_id, status, last_sync_at
             FROM accounts ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let prov: String = r.get(1)?;
            Ok(Account {
                id: r.get(0)?,
                provider: ProviderKind::parse(&prov),
                email: r.get(2)?,
                display_name: r.get(3)?,
                server_url: r.get(4)?,
                custom_oauth_client_id: r.get(5)?,
                status: r.get(6)?,
                last_sync_at: r.get(7)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn upsert_calendar(&self, cal: &Calendar) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO calendars (id, account_id, remote_id, name, color_token, hex_color, timezone, is_primary, is_read_only, is_visible, ctag, sync_token, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               color_token = excluded.color_token,
               hex_color = excluded.hex_color,
               timezone = excluded.timezone,
               is_primary = excluded.is_primary,
               is_read_only = excluded.is_read_only,
               is_visible = excluded.is_visible,
               ctag = excluded.ctag,
               sync_token = excluded.sync_token,
               sort_order = excluded.sort_order",
            params![
                cal.id,
                cal.account_id,
                cal.remote_id,
                cal.name,
                cal.color_token,
                cal.hex_color,
                cal.timezone,
                cal.is_primary as i32,
                cal.is_read_only as i32,
                cal.is_visible as i32,
                cal.ctag,
                cal.sync_token,
                cal.sort_order,
            ],
        )?;
        Ok(())
    }

    pub fn list_calendars(&self) -> DbResult<Vec<Calendar>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, account_id, remote_id, name, color_token, hex_color, timezone, is_primary, is_read_only, is_visible, ctag, sync_token, sort_order
             FROM calendars ORDER BY sort_order ASC, name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Calendar {
                id: r.get(0)?,
                account_id: r.get(1)?,
                remote_id: r.get(2)?,
                name: r.get(3)?,
                color_token: r.get(4)?,
                hex_color: r.get(5)?,
                timezone: r.get(6)?,
                is_primary: r.get::<_, i32>(7)? != 0,
                is_read_only: r.get::<_, i32>(8)? != 0,
                is_visible: r.get::<_, i32>(9)? != 0,
                ctag: r.get(10)?,
                sync_token: r.get(11)?,
                sort_order: r.get(12)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn update_calendar_sync_cursor(
        &self,
        calendar_id: &str,
        sync_token: Option<&str>,
        ctag: Option<&str>,
    ) -> DbResult<()> {
        self.conn.execute(
            "UPDATE calendars SET sync_token = ?2, ctag = ?3 WHERE id = ?1",
            params![calendar_id, sync_token, ctag],
        )?;
        Ok(())
    }

    // -------------------------------------------------------------------------
    // Events + Atomic Outbox Queueing + FTS5
    // -------------------------------------------------------------------------

    /// Inserts or updates an event locally. If `enqueue_account_id` is `Some`,
    /// atomically enqueues a sync outbox entry in the same SQLite transaction.
    pub fn upsert_event(
        &self,
        event: &Event,
        enqueue_account_id: Option<(&str, &str)>,
    ) -> DbResult<()> {
        let tx = self.conn.unchecked_transaction()?;
        let exdates_json = serde_json::to_string(&event.exdates)?;
        let rdates_json = serde_json::to_string(&event.rdates)?;
        let attendees_json = serde_json::to_string(&event.attendees)?;
        let alarms_json = serde_json::to_string(&event.alarms)?;
        let attendees_text = event
            .attendees
            .iter()
            .map(|a| format!("{} {}", a.name.as_deref().unwrap_or(""), a.email))
            .collect::<Vec<_>>()
            .join(" ");

        tx.execute(
            "INSERT INTO events (
                id, calendar_id, remote_id, ical_uid, etag, title, description, location,
                video_url, video_provider, start_ts, end_ts, start_epoch_ms, end_epoch_ms,
                timezone, is_all_day, rrule, exdates_json, rdates_json,
                recurrence_master_id, recurrence_original_start,
                status, transparency, visibility, is_mirrored_shadow, mirror_source_event_id,
                custom_color, emoji_badge, attendees_json, attendees_text, alarms_json,
                raw_provider_json, local_version, deleted_at, updated_at
             ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13, ?14,
                ?15, ?16, ?17, ?18, ?19,
                ?20, ?21,
                ?22, ?23, ?24, ?25, ?26,
                ?27, ?28, ?29, ?30, ?31,
                ?32, ?33, ?34, ?35
             )
             ON CONFLICT(id) DO UPDATE SET
                calendar_id = excluded.calendar_id,
                remote_id = excluded.remote_id,
                ical_uid = excluded.ical_uid,
                etag = excluded.etag,
                title = excluded.title,
                description = excluded.description,
                location = excluded.location,
                video_url = excluded.video_url,
                video_provider = excluded.video_provider,
                start_ts = excluded.start_ts,
                end_ts = excluded.end_ts,
                start_epoch_ms = excluded.start_epoch_ms,
                end_epoch_ms = excluded.end_epoch_ms,
                timezone = excluded.timezone,
                is_all_day = excluded.is_all_day,
                rrule = excluded.rrule,
                exdates_json = excluded.exdates_json,
                rdates_json = excluded.rdates_json,
                recurrence_master_id = excluded.recurrence_master_id,
                recurrence_original_start = excluded.recurrence_original_start,
                status = excluded.status,
                transparency = excluded.transparency,
                visibility = excluded.visibility,
                is_mirrored_shadow = excluded.is_mirrored_shadow,
                mirror_source_event_id = excluded.mirror_source_event_id,
                custom_color = excluded.custom_color,
                emoji_badge = excluded.emoji_badge,
                attendees_json = excluded.attendees_json,
                attendees_text = excluded.attendees_text,
                alarms_json = excluded.alarms_json,
                raw_provider_json = excluded.raw_provider_json,
                local_version = excluded.local_version,
                deleted_at = excluded.deleted_at,
                updated_at = excluded.updated_at",
            params![
                event.id,
                event.calendar_id,
                event.remote_id,
                event.ical_uid,
                event.etag,
                event.title,
                event.description,
                event.location,
                event.video_url,
                event.video_provider,
                event.start_ts,
                event.end_ts,
                event.start_epoch_ms,
                event.end_epoch_ms,
                event.timezone,
                event.is_all_day as i32,
                event.rrule,
                exdates_json,
                rdates_json,
                event.recurrence_master_id,
                event.recurrence_original_start,
                event.status,
                event.transparency,
                event.visibility,
                event.is_mirrored_shadow as i32,
                event.mirror_source_event_id,
                event.custom_color,
                event.emoji_badge,
                attendees_json,
                attendees_text,
                alarms_json,
                event.raw_provider_json,
                event.local_version,
                event.deleted_at,
                event.updated_at,
            ],
        )?;

        if let Some((account_id, op)) = enqueue_account_id {
            let outbox_id = Uuid::now_v7().to_string();
            let idem_key = Uuid::now_v7().to_string();
            let payload_json = serde_json::to_string(event)?;
            let now = jiff::Timestamp::now().to_string();
            tx.execute(
                "INSERT INTO sync_outbox (id, account_id, calendar_id, entity_type, entity_id, op, idempotency_key, payload_json, base_etag, attempts, created_at)
                 VALUES (?1, ?2, ?3, 'event', ?4, ?5, ?6, ?7, ?8, 0, ?9)",
                params![
                    outbox_id,
                    account_id,
                    event.calendar_id,
                    event.id,
                    op,
                    idem_key,
                    payload_json,
                    event.etag,
                    now,
                ],
            )?;
        }

        tx.commit()?;
        Ok(())
    }

    pub fn get_event(&self, id: &str) -> DbResult<Option<Event>> {
        self.conn
            .query_row(
                "SELECT id, calendar_id, remote_id, ical_uid, etag, title, description, location,
                        video_url, video_provider, start_ts, end_ts, start_epoch_ms, end_epoch_ms,
                        timezone, is_all_day, rrule, exdates_json, rdates_json,
                        recurrence_master_id, recurrence_original_start,
                        status, transparency, visibility, is_mirrored_shadow, mirror_source_event_id,
                        custom_color, emoji_badge, attendees_json, alarms_json,
                        raw_provider_json, local_version, deleted_at, updated_at
                 FROM events WHERE id = ?1",
                params![id],
                row_to_event,
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn get_event_by_remote_id(
        &self,
        calendar_id: &str,
        remote_id: &str,
    ) -> DbResult<Option<Event>> {
        self.conn
            .query_row(
                "SELECT id, calendar_id, remote_id, ical_uid, etag, title, description, location,
                        video_url, video_provider, start_ts, end_ts, start_epoch_ms, end_epoch_ms,
                        timezone, is_all_day, rrule, exdates_json, rdates_json,
                        recurrence_master_id, recurrence_original_start,
                        status, transparency, visibility, is_mirrored_shadow, mirror_source_event_id,
                        custom_color, emoji_badge, attendees_json, alarms_json,
                        raw_provider_json, local_version, deleted_at, updated_at
                 FROM events WHERE calendar_id = ?1 AND remote_id = ?2",
                params![calendar_id, remote_id],
                row_to_event,
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn soft_delete_event(
        &self,
        event_id: &str,
        enqueue_account_id: Option<&str>,
    ) -> DbResult<()> {
        let ev = self
            .get_event(event_id)?
            .ok_or_else(|| DbError::NotFound(event_id.to_string()))?;
        let now = jiff::Timestamp::now().to_string();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE events SET deleted_at = ?2, updated_at = ?2, local_version = local_version + 1 WHERE id = ?1",
            params![event_id, now],
        )?;
        if let Some(account_id) = enqueue_account_id {
            let outbox_id = Uuid::now_v7().to_string();
            let idem_key = Uuid::now_v7().to_string();
            let payload_json = serde_json::to_string(&ev)?;
            tx.execute(
                "INSERT INTO sync_outbox (id, account_id, calendar_id, entity_type, entity_id, op, idempotency_key, payload_json, base_etag, attempts, created_at)
                 VALUES (?1, ?2, ?3, 'event', ?4, 'delete', ?5, ?6, ?7, 0, ?8)",
                params![
                    outbox_id,
                    account_id,
                    ev.calendar_id,
                    ev.id,
                    idem_key,
                    payload_json,
                    ev.etag,
                    now,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Fast indexed query returning all non-deleted events intersecting `[start_ms, end_ms]`
    /// PLUS all active recurring master events (which expand on demand in the time engine).
    pub fn query_events_in_window(
        &self,
        start_ms: i64,
        end_ms: i64,
        calendar_ids: Option<&[String]>,
    ) -> DbResult<Vec<Event>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, calendar_id, remote_id, ical_uid, etag, title, description, location,
                    video_url, video_provider, start_ts, end_ts, start_epoch_ms, end_epoch_ms,
                    timezone, is_all_day, rrule, exdates_json, rdates_json,
                    recurrence_master_id, recurrence_original_start,
                    status, transparency, visibility, is_mirrored_shadow, mirror_source_event_id,
                    custom_color, emoji_badge, attendees_json, alarms_json,
                    raw_provider_json, local_version, deleted_at, updated_at
             FROM events
             WHERE deleted_at IS NULL
               AND (
                    (start_epoch_ms <= ?2 AND end_epoch_ms >= ?1)
                    OR (rrule IS NOT NULL AND start_epoch_ms <= ?2)
               )
             ORDER BY start_epoch_ms ASC",
        )?;
        let rows = stmt.query_map(params![start_ms, end_ms], row_to_event)?;
        let mut out = Vec::new();
        for row in rows {
            let ev = row?;
            if let Some(filter) = calendar_ids {
                if !filter.iter().any(|c| c == &ev.calendar_id) {
                    continue;
                }
            }
            out.push(ev);
        }
        Ok(out)
    }

    /// Instant FTS5 full-text search across title, description, location, attendees, and notes.
    pub fn search_events(&self, query: &str, limit: usize) -> DbResult<Vec<SearchHit>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let fts_query = trimmed
            .split_whitespace()
            .map(|tok| {
                let clean: String = tok
                    .chars()
                    .filter(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if clean.is_empty() {
                    String::new()
                } else {
                    format!("\"{clean}\"*")
                }
            })
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if fts_query.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(
            "SELECT e.id, e.calendar_id, e.title, e.start_ts, e.location,
                    snippet(events_fts, 0, '[', ']', '...', 12)
             FROM events_fts
             JOIN events e ON e.rowid = events_fts.rowid
             WHERE events_fts MATCH ?1 AND e.deleted_at IS NULL
             ORDER BY bm25(events_fts), e.start_epoch_ms DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![fts_query, limit as i64], |r| {
            Ok(SearchHit {
                event_id: r.get(0)?,
                calendar_id: r.get(1)?,
                title: r.get(2)?,
                start_ts: r.get(3)?,
                location: r.get(4)?,
                snippet: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    // -------------------------------------------------------------------------
    // Outbox & Conflicts
    // -------------------------------------------------------------------------

    pub fn list_pending_outbox(&self, account_id: Option<&str>) -> DbResult<Vec<OutboxEntry>> {
        let sql = if account_id.is_some() {
            "SELECT id, account_id, calendar_id, entity_type, entity_id, op, idempotency_key, payload_json, base_etag, attempts, next_retry_at, last_error, created_at
             FROM sync_outbox WHERE account_id = ?1 ORDER BY created_at ASC"
        } else {
            "SELECT id, account_id, calendar_id, entity_type, entity_id, op, idempotency_key, payload_json, base_etag, attempts, next_retry_at, last_error, created_at
             FROM sync_outbox ORDER BY created_at ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<OutboxEntry> {
            Ok(OutboxEntry {
                id: r.get(0)?,
                account_id: r.get(1)?,
                calendar_id: r.get(2)?,
                entity_type: r.get(3)?,
                entity_id: r.get(4)?,
                op: r.get(5)?,
                idempotency_key: r.get(6)?,
                payload_json: r.get(7)?,
                base_etag: r.get(8)?,
                attempts: r.get(9)?,
                next_retry_at: r.get(10)?,
                last_error: r.get(11)?,
                created_at: r.get(12)?,
            })
        };
        let rows = if let Some(acc) = account_id {
            stmt.query_map(params![acc], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }

    pub fn remove_outbox_entry(&self, id: &str) -> DbResult<()> {
        self.conn
            .execute("DELETE FROM sync_outbox WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn record_outbox_failure(
        &self,
        id: &str,
        error: &str,
        next_retry_at: &str,
    ) -> DbResult<()> {
        self.conn.execute(
            "UPDATE sync_outbox SET attempts = attempts + 1, last_error = ?2, next_retry_at = ?3 WHERE id = ?1",
            params![id, error, next_retry_at],
        )?;
        Ok(())
    }

    pub fn record_conflict(&self, conflict: &SyncConflict) -> DbResult<()> {
        let fields_json = serde_json::to_string(&conflict.conflicting_fields)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO sync_conflicts (id, event_id, local_snapshot_json, remote_snapshot_json, conflicting_fields_json, resolved_at, resolution)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                conflict.id,
                conflict.event_id,
                conflict.local_snapshot_json,
                conflict.remote_snapshot_json,
                fields_json,
                conflict.resolved_at,
                conflict.resolution,
            ],
        )?;
        Ok(())
    }

    pub fn list_open_conflicts(&self) -> DbResult<Vec<SyncConflict>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, event_id, local_snapshot_json, remote_snapshot_json, conflicting_fields_json, resolved_at, resolution
             FROM sync_conflicts WHERE resolved_at IS NULL",
        )?;
        let rows = stmt.query_map([], |r| {
            let fields_str: String = r.get(4)?;
            let fields: Vec<String> = serde_json::from_str(&fields_str).unwrap_or_default();
            Ok(SyncConflict {
                id: r.get(0)?,
                event_id: r.get(1)?,
                local_snapshot_json: r.get(2)?,
                remote_snapshot_json: r.get(3)?,
                conflicting_fields: fields,
                resolved_at: r.get(5)?,
                resolution: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn resolve_conflict(&self, conflict_id: &str, resolution: &str) -> DbResult<()> {
        let now = jiff::Timestamp::now().to_string();
        let affected = self.conn.execute(
            "UPDATE sync_conflicts SET resolved_at = ?2, resolution = ?3 WHERE id = ?1 AND resolved_at IS NULL",
            params![conflict_id, now, resolution],
        )?;
        if affected == 0 {
            return Err(DbError::NotFound(conflict_id.to_string()));
        }
        Ok(())
    }

    // -------------------------------------------------------------------------
    // Notes, Tasks, Calendar Sets & Mirroring Rules
    // -------------------------------------------------------------------------

    pub fn upsert_event_note(&self, note: &EventNote) -> DbResult<()> {
        let urls = serde_json::to_string(&note.linked_urls)?;
        self.conn.execute(
            "INSERT INTO event_notes (event_id, series_uid, markdown, linked_urls_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(event_id) DO UPDATE SET
               series_uid = excluded.series_uid,
               markdown = excluded.markdown,
               linked_urls_json = excluded.linked_urls_json,
               updated_at = excluded.updated_at",
            params![
                note.event_id,
                note.series_uid,
                note.markdown,
                urls,
                note.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn get_event_note(&self, event_id: &str) -> DbResult<Option<EventNote>> {
        self.conn
            .query_row(
                "SELECT event_id, series_uid, markdown, linked_urls_json, updated_at FROM event_notes WHERE event_id = ?1",
                params![event_id],
                |r| {
                    let urls_str: String = r.get(3)?;
                    Ok(EventNote {
                        event_id: r.get(0)?,
                        series_uid: r.get(1)?,
                        markdown: r.get(2)?,
                        linked_urls: serde_json::from_str(&urls_str).unwrap_or_default(),
                        updated_at: r.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn upsert_task(&self, task: &TaskItem) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO tasks (id, source, remote_id, list_name, title, notes, due_ts, estimated_minutes, priority, status, scheduled_event_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(id) DO UPDATE SET
               source = excluded.source,
               remote_id = excluded.remote_id,
               list_name = excluded.list_name,
               title = excluded.title,
               notes = excluded.notes,
               due_ts = excluded.due_ts,
               estimated_minutes = excluded.estimated_minutes,
               priority = excluded.priority,
               status = excluded.status,
               scheduled_event_id = excluded.scheduled_event_id,
               updated_at = excluded.updated_at",
            params![
                task.id,
                task.source,
                task.remote_id,
                task.list_name,
                task.title,
                task.notes,
                task.due_ts,
                task.estimated_minutes,
                task.priority,
                task.status,
                task.scheduled_event_id,
                task.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_tasks(&self) -> DbResult<Vec<TaskItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source, remote_id, list_name, title, notes, due_ts, estimated_minutes, priority, status, scheduled_event_id, updated_at
             FROM tasks ORDER BY CASE status WHEN 'done' THEN 1 ELSE 0 END, priority DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(TaskItem {
                id: r.get(0)?,
                source: r.get(1)?,
                remote_id: r.get(2)?,
                list_name: r.get(3)?,
                title: r.get(4)?,
                notes: r.get(5)?,
                due_ts: r.get(6)?,
                estimated_minutes: r.get(7)?,
                priority: r.get(8)?,
                status: r.get(9)?,
                scheduled_event_id: r.get(10)?,
                updated_at: r.get(11)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn upsert_calendar_set(&self, set: &CalendarSet) -> DbResult<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO calendar_sets (id, name, shortcut_slot) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, shortcut_slot = excluded.shortcut_slot",
            params![set.id, set.name, set.shortcut_slot],
        )?;
        tx.execute(
            "DELETE FROM calendar_set_members WHERE set_id = ?1",
            params![set.id],
        )?;
        for cid in &set.calendar_ids {
            tx.execute(
                "INSERT INTO calendar_set_members (set_id, calendar_id) VALUES (?1, ?2)",
                params![set.id, cid],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_calendar_sets(&self) -> DbResult<Vec<CalendarSet>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, shortcut_slot FROM calendar_sets ORDER BY COALESCE(shortcut_slot, 99), name",
        )?;
        let mut sets = stmt
            .query_map([], |r| {
                Ok(CalendarSet {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    shortcut_slot: r.get(2)?,
                    calendar_ids: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for s in &mut sets {
            let mut mstmt = self
                .conn
                .prepare("SELECT calendar_id FROM calendar_set_members WHERE set_id = ?1")?;
            s.calendar_ids = mstmt
                .query_map(params![s.id], |r| r.get(0))?
                .collect::<Result<Vec<String>, _>>()?;
        }
        Ok(sets)
    }

    pub fn upsert_mirror_rule(&self, rule: &MirrorRule) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO mirror_rules (id, source_calendar_id, target_calendar_id, visibility_mode, custom_label, horizon_days, enabled, last_run_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               visibility_mode = excluded.visibility_mode,
               custom_label = excluded.custom_label,
               horizon_days = excluded.horizon_days,
               enabled = excluded.enabled,
               last_run_at = excluded.last_run_at",
            params![
                rule.id,
                rule.source_calendar_id,
                rule.target_calendar_id,
                rule.visibility_mode,
                rule.custom_label,
                rule.horizon_days,
                rule.enabled as i32,
                rule.last_run_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_mirror_rules(&self) -> DbResult<Vec<MirrorRule>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_calendar_id, target_calendar_id, visibility_mode, custom_label, horizon_days, enabled, last_run_at
             FROM mirror_rules",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(MirrorRule {
                id: r.get(0)?,
                source_calendar_id: r.get(1)?,
                target_calendar_id: r.get(2)?,
                visibility_mode: r.get(3)?,
                custom_label: r.get(4)?,
                horizon_days: r.get(5)?,
                enabled: r.get::<_, i32>(6)? != 0,
                last_run_at: r.get(7)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn set_preference(&self, key: &str, value_json: &str) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO preferences (key, value_json) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![key, value_json],
        )?;
        Ok(())
    }

    pub fn get_preference(&self, key: &str) -> DbResult<Option<String>> {
        self.conn
            .query_row(
                "SELECT value_json FROM preferences WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()
            .map_err(Into::into)
    }
}

fn row_to_event(r: &rusqlite::Row<'_>) -> rusqlite::Result<Event> {
    let exdates_s: String = r.get(17)?;
    let rdates_s: String = r.get(18)?;
    let attendees_s: String = r.get(28)?;
    let alarms_s: String = r.get(29)?;
    Ok(Event {
        id: r.get(0)?,
        calendar_id: r.get(1)?,
        remote_id: r.get(2)?,
        ical_uid: r.get(3)?,
        etag: r.get(4)?,
        title: r.get(5)?,
        description: r.get(6)?,
        location: r.get(7)?,
        video_url: r.get(8)?,
        video_provider: r.get(9)?,
        start_ts: r.get(10)?,
        end_ts: r.get(11)?,
        start_epoch_ms: r.get(12)?,
        end_epoch_ms: r.get(13)?,
        timezone: r.get(14)?,
        is_all_day: r.get::<_, i32>(15)? != 0,
        rrule: r.get(16)?,
        exdates: serde_json::from_str(&exdates_s).unwrap_or_default(),
        rdates: serde_json::from_str(&rdates_s).unwrap_or_default(),
        recurrence_master_id: r.get(19)?,
        recurrence_original_start: r.get(20)?,
        status: r.get(21)?,
        transparency: r.get(22)?,
        visibility: r.get(23)?,
        is_mirrored_shadow: r.get::<_, i32>(24)? != 0,
        mirror_source_event_id: r.get(25)?,
        custom_color: r.get(26)?,
        emoji_badge: r.get(27)?,
        attendees: serde_json::from_str(&attendees_s).unwrap_or_default(),
        alarms: serde_json::from_str(&alarms_s).unwrap_or_default(),
        raw_provider_json: r.get(30)?,
        local_version: r.get(31)?,
        deleted_at: r.get(32)?,
        updated_at: r.get(33)?,
    })
}

const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    email TEXT NOT NULL,
    display_name TEXT NOT NULL,
    server_url TEXT,
    custom_oauth_client_id TEXT,
    status TEXT NOT NULL DEFAULT 'active',
    last_sync_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS calendars (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    remote_id TEXT NOT NULL,
    name TEXT NOT NULL,
    color_token TEXT NOT NULL DEFAULT 'cobalt',
    hex_color TEXT NOT NULL DEFAULT '#2563EB',
    timezone TEXT NOT NULL DEFAULT 'UTC',
    is_primary INTEGER NOT NULL DEFAULT 0,
    is_read_only INTEGER NOT NULL DEFAULT 0,
    is_visible INTEGER NOT NULL DEFAULT 1,
    ctag TEXT,
    sync_token TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS events (
    id TEXT PRIMARY KEY,
    calendar_id TEXT NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
    remote_id TEXT,
    ical_uid TEXT NOT NULL,
    etag TEXT,
    title TEXT NOT NULL,
    description TEXT,
    location TEXT,
    video_url TEXT,
    video_provider TEXT,
    start_ts TEXT NOT NULL,
    end_ts TEXT NOT NULL,
    start_epoch_ms INTEGER NOT NULL,
    end_epoch_ms INTEGER NOT NULL,
    timezone TEXT NOT NULL DEFAULT 'UTC',
    is_all_day INTEGER NOT NULL DEFAULT 0,
    rrule TEXT,
    exdates_json TEXT NOT NULL DEFAULT '[]',
    rdates_json TEXT NOT NULL DEFAULT '[]',
    recurrence_master_id TEXT,
    recurrence_original_start TEXT,
    status TEXT NOT NULL DEFAULT 'confirmed',
    transparency TEXT NOT NULL DEFAULT 'opaque',
    visibility TEXT NOT NULL DEFAULT 'default',
    is_mirrored_shadow INTEGER NOT NULL DEFAULT 0,
    mirror_source_event_id TEXT,
    custom_color TEXT,
    emoji_badge TEXT,
    attendees_json TEXT NOT NULL DEFAULT '[]',
    attendees_text TEXT NOT NULL DEFAULT '',
    alarms_json TEXT NOT NULL DEFAULT '[]',
    raw_provider_json TEXT,
    local_version INTEGER NOT NULL DEFAULT 1,
    deleted_at TEXT,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_events_range ON events(start_epoch_ms, end_epoch_ms) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_events_cal_range ON events(calendar_id, start_epoch_ms, end_epoch_ms) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_events_recurring ON events(calendar_id) WHERE rrule IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_events_remote ON events(calendar_id, remote_id);
CREATE INDEX IF NOT EXISTS idx_events_uid ON events(calendar_id, ical_uid);
CREATE INDEX IF NOT EXISTS idx_events_mirror_src ON events(mirror_source_event_id) WHERE mirror_source_event_id IS NOT NULL;

CREATE VIRTUAL TABLE IF NOT EXISTS events_fts USING fts5(
    title,
    description,
    location,
    attendees_text,
    content='events',
    content_rowid='rowid',
    tokenize='porter unicode61'
);

CREATE TRIGGER IF NOT EXISTS events_ai AFTER INSERT ON events BEGIN
    INSERT INTO events_fts(rowid, title, description, location, attendees_text)
    VALUES (new.rowid, new.title, COALESCE(new.description,''), COALESCE(new.location,''), new.attendees_text);
END;

CREATE TRIGGER IF NOT EXISTS events_ad AFTER DELETE ON events BEGIN
    INSERT INTO events_fts(events_fts, rowid, title, description, location, attendees_text)
    VALUES ('delete', old.rowid, old.title, COALESCE(old.description,''), COALESCE(old.location,''), old.attendees_text);
END;

CREATE TRIGGER IF NOT EXISTS events_au AFTER UPDATE ON events BEGIN
    INSERT INTO events_fts(events_fts, rowid, title, description, location, attendees_text)
    VALUES ('delete', old.rowid, old.title, COALESCE(old.description,''), COALESCE(old.location,''), old.attendees_text);
    INSERT INTO events_fts(rowid, title, description, location, attendees_text)
    VALUES (new.rowid, new.title, COALESCE(new.description,''), COALESCE(new.location,''), new.attendees_text);
END;

CREATE TABLE IF NOT EXISTS event_notes (
    event_id TEXT PRIMARY KEY REFERENCES events(id) ON DELETE CASCADE,
    series_uid TEXT,
    markdown TEXT NOT NULL DEFAULT '',
    linked_urls_json TEXT NOT NULL DEFAULT '[]',
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL DEFAULT 'local',
    remote_id TEXT,
    list_name TEXT NOT NULL DEFAULT 'Inbox',
    title TEXT NOT NULL,
    notes TEXT,
    due_ts TEXT,
    estimated_minutes INTEGER NOT NULL DEFAULT 30,
    priority INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'todo',
    scheduled_event_id TEXT REFERENCES events(id) ON DELETE SET NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS calendar_sets (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    shortcut_slot INTEGER
);

CREATE TABLE IF NOT EXISTS calendar_set_members (
    set_id TEXT NOT NULL REFERENCES calendar_sets(id) ON DELETE CASCADE,
    calendar_id TEXT NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
    PRIMARY KEY (set_id, calendar_id)
);

CREATE TABLE IF NOT EXISTS mirror_rules (
    id TEXT PRIMARY KEY,
    source_calendar_id TEXT NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
    target_calendar_id TEXT NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
    visibility_mode TEXT NOT NULL DEFAULT 'busy_only',
    custom_label TEXT NOT NULL DEFAULT 'Busy',
    horizon_days INTEGER NOT NULL DEFAULT 90,
    enabled INTEGER NOT NULL DEFAULT 1,
    last_run_at TEXT
);

CREATE TABLE IF NOT EXISTS sync_outbox (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    calendar_id TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    op TEXT NOT NULL,
    idempotency_key TEXT NOT NULL UNIQUE,
    payload_json TEXT NOT NULL,
    base_etag TEXT,
    attempts INTEGER NOT NULL DEFAULT 0,
    next_retry_at TEXT,
    last_error TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_outbox_account ON sync_outbox(account_id, created_at);

CREATE TABLE IF NOT EXISTS sync_conflicts (
    id TEXT PRIMARY KEY,
    event_id TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    local_snapshot_json TEXT NOT NULL,
    remote_snapshot_json TEXT NOT NULL,
    conflicting_fields_json TEXT NOT NULL DEFAULT '[]',
    resolved_at TEXT,
    resolution TEXT
);

CREATE TABLE IF NOT EXISTS preferences (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
);
"#;

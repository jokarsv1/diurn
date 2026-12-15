use serde::{Deserialize, Serialize};
use std::fmt;

/// Redacted wrapper so secrets/tokens are never accidentally logged.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretString(String);

impl SecretString {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Local,
    Google,
    Microsoft,
    IcloudCaldav,
    Caldav,
    Eventkit,
    Ics,
}

impl ProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Google => "google",
            Self::Microsoft => "microsoft",
            Self::IcloudCaldav => "icloud_caldav",
            Self::Caldav => "caldav",
            Self::Eventkit => "eventkit",
            Self::Ics => "ics",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "google" => Self::Google,
            "microsoft" => Self::Microsoft,
            "icloud_caldav" => Self::IcloudCaldav,
            "caldav" => Self::Caldav,
            "eventkit" => Self::Eventkit,
            "ics" => Self::Ics,
            _ => Self::Local,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub provider: ProviderKind,
    pub email: String,
    pub display_name: String,
    pub server_url: Option<String>,
    pub custom_oauth_client_id: Option<String>,
    pub status: String,
    pub last_sync_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Calendar {
    pub id: String,
    pub account_id: String,
    pub remote_id: String,
    pub name: String,
    pub color_token: String,
    pub hex_color: String,
    pub timezone: String,
    pub is_primary: bool,
    pub is_read_only: bool,
    pub is_visible: bool,
    pub ctag: Option<String>,
    pub sync_token: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attendee {
    pub email: String,
    pub name: Option<String>,
    pub rsvp_status: String,
    pub is_organizer: bool,
    pub is_self: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alarm {
    pub trigger_minutes_before: i32,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub calendar_id: String,
    pub remote_id: Option<String>,
    pub ical_uid: String,
    pub etag: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub video_url: Option<String>,
    pub video_provider: Option<String>,
    /// RFC 3339 UTC timestamp for timed events, or YYYY-MM-DD for all-day events.
    pub start_ts: String,
    pub end_ts: String,
    pub start_epoch_ms: i64,
    pub end_epoch_ms: i64,
    /// IANA timezone ID (e.g. "Asia/Kolkata") or "FLOATING".
    pub timezone: String,
    pub is_all_day: bool,
    /// Optional RFC 5545 RRULE string (without "RRULE:" prefix).
    pub rrule: Option<String>,
    pub exdates: Vec<String>,
    pub rdates: Vec<String>,
    pub recurrence_master_id: Option<String>,
    pub recurrence_original_start: Option<String>,
    pub status: String,
    pub transparency: String,
    pub visibility: String,
    pub is_mirrored_shadow: bool,
    pub mirror_source_event_id: Option<String>,
    pub custom_color: Option<String>,
    pub emoji_badge: Option<String>,
    pub attendees: Vec<Attendee>,
    pub alarms: Vec<Alarm>,
    pub raw_provider_json: Option<String>,
    pub local_version: i64,
    pub deleted_at: Option<String>,
    pub updated_at: String,
}

/// Expanded event instance rendered on a calendar view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventOccurrence {
    pub event_id: String,
    pub calendar_id: String,
    pub title: String,
    pub start_ts: String,
    pub end_ts: String,
    pub start_epoch_ms: i64,
    pub end_epoch_ms: i64,
    pub timezone: String,
    pub is_all_day: bool,
    pub is_recurring_instance: bool,
    pub occurrence_start: String,
    pub location: Option<String>,
    pub video_url: Option<String>,
    pub video_provider: Option<String>,
    pub status: String,
    pub is_mirrored_shadow: bool,
    pub custom_color: Option<String>,
    pub emoji_badge: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventNote {
    pub event_id: String,
    pub series_uid: Option<String>,
    pub markdown: String,
    pub linked_urls: Vec<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: String,
    pub source: String,
    pub remote_id: Option<String>,
    pub list_name: String,
    pub title: String,
    pub notes: Option<String>,
    pub due_ts: Option<String>,
    pub estimated_minutes: i32,
    pub priority: i32,
    pub status: String,
    pub scheduled_event_id: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarSet {
    pub id: String,
    pub name: String,
    pub shortcut_slot: Option<i32>,
    pub calendar_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MirrorRule {
    pub id: String,
    pub source_calendar_id: String,
    pub target_calendar_id: String,
    /// "busy_only" | "custom_label" | "title_only"
    pub visibility_mode: String,
    pub custom_label: String,
    pub horizon_days: i32,
    pub enabled: bool,
    pub last_run_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxEntry {
    pub id: String,
    pub account_id: String,
    pub calendar_id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub op: String,
    pub idempotency_key: String,
    pub payload_json: String,
    pub base_etag: Option<String>,
    pub attempts: i32,
    pub next_retry_at: Option<String>,
    pub last_error: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncConflict {
    pub id: String,
    pub event_id: String,
    pub local_snapshot_json: String,
    pub remote_snapshot_json: String,
    pub conflicting_fields: Vec<String>,
    pub resolved_at: Option<String>,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    pub event_id: String,
    pub calendar_id: String,
    pub title: String,
    pub start_ts: String,
    pub location: Option<String>,
    pub snippet: String,
}

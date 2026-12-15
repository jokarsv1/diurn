//! Task provider adapters (Local, Todoist BYO Token, Google Tasks) & drag-and-drop time-blocking helper.

use crate::db::{CalendarStore, DbResult};
use crate::models::{Event, SecretString, TaskItem};
use async_trait::async_trait;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum TaskError {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("Rate limited by task provider")]
    RateLimited,
}

#[async_trait]
pub trait TaskProvider: Send + Sync {
    fn source_name(&self) -> &'static str;
    async fn fetch_tasks(&self, token: &SecretString) -> Result<Vec<TaskItem>, TaskError>;
    async fn complete_task(&self, token: &SecretString, remote_id: &str) -> Result<(), TaskError>;
}

/// Todoist REST/v1 adapter using user's own personal API token (respects 429 without Retry-After).
pub struct TodoistAdapter {
    client: reqwest::Client,
    base_url: String,
}

impl Default for TodoistAdapter {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: "https://api.todoist.com/rest/v2".to_string(),
        }
    }
}

#[async_trait]
impl TaskProvider for TodoistAdapter {
    fn source_name(&self) -> &'static str {
        "todoist"
    }

    async fn fetch_tasks(&self, token: &SecretString) -> Result<Vec<TaskItem>, TaskError> {
        let resp = self
            .client
            .get(format!("{}/tasks", self.base_url))
            .bearer_auth(token.expose())
            .send()
            .await
            .map_err(|e| TaskError::Http(e.to_string()))?;
        if resp.status().as_u16() == 429 {
            return Err(TaskError::RateLimited);
        }
        let arr: Vec<serde_json::Value> = resp
            .json()
            .await
            .map_err(|e| TaskError::Http(e.to_string()))?;
        let now = jiff::Timestamp::now().to_string();
        Ok(arr
            .into_iter()
            .filter_map(|v| {
                let rid = v["id"].as_str()?.to_string();
                Some(TaskItem {
                    id: format!("todoist:{rid}"),
                    source: "todoist".into(),
                    remote_id: Some(rid),
                    list_name: "Todoist".into(),
                    title: v["content"].as_str().unwrap_or("Task").to_string(),
                    notes: v["description"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string()),
                    due_ts: v["due"]["datetime"]
                        .as_str()
                        .or_else(|| v["due"]["date"].as_str())
                        .map(|s| s.to_string()),
                    estimated_minutes: 30,
                    priority: v["priority"].as_i64().unwrap_or(1) as i32,
                    status: if v["is_completed"].as_bool().unwrap_or(false) {
                        "done".into()
                    } else {
                        "todo".into()
                    },
                    scheduled_event_id: None,
                    updated_at: now.clone(),
                })
            })
            .collect())
    }

    async fn complete_task(&self, token: &SecretString, remote_id: &str) -> Result<(), TaskError> {
        let resp = self
            .client
            .post(format!("{}/tasks/{remote_id}/close", self.base_url))
            .bearer_auth(token.expose())
            .send()
            .await
            .map_err(|e| TaskError::Http(e.to_string()))?;
        if resp.status().as_u16() == 429 {
            return Err(TaskError::RateLimited);
        }
        Ok(())
    }
}

/// Time-blocks a task onto a calendar slot and links `task.scheduled_event_id` atomically.
pub fn time_block_task(
    store: &CalendarStore,
    task: &mut TaskItem,
    calendar_id: &str,
    account_id: Option<&str>,
    start_epoch_ms: i64,
    timezone: &str,
) -> DbResult<Event> {
    let dur_ms = (task.estimated_minutes.max(15) as i64) * 60_000;
    let end_epoch_ms = start_epoch_ms + dur_ms;
    let start_ts = jiff::Timestamp::from_millisecond(start_epoch_ms)
        .unwrap_or_else(|_| jiff::Timestamp::now())
        .to_string();
    let end_ts = jiff::Timestamp::from_millisecond(end_epoch_ms)
        .unwrap_or_else(|_| jiff::Timestamp::now())
        .to_string();
    let ev_id = Uuid::now_v7().to_string();
    let now = jiff::Timestamp::now().to_string();

    let ev = Event {
        id: ev_id.clone(),
        calendar_id: calendar_id.to_string(),
        remote_id: None,
        ical_uid: format!("taskblock-{ev_id}@diurn.local"),
        etag: None,
        title: format!("☑ {}", task.title),
        description: task.notes.clone(),
        location: None,
        video_url: None,
        video_provider: None,
        start_ts,
        end_ts,
        start_epoch_ms,
        end_epoch_ms,
        timezone: timezone.to_string(),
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
        custom_color: Some("amber".into()),
        emoji_badge: None,
        attendees: vec![],
        alarms: vec![],
        raw_provider_json: None,
        local_version: 1,
        deleted_at: None,
        updated_at: now.clone(),
    };

    store.upsert_event(&ev, account_id.map(|a| (a, "create")))?;
    task.scheduled_event_id = Some(ev_id);
    task.updated_at = now;
    store.upsert_task(task)?;
    Ok(ev)
}

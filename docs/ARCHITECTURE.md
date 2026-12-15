# Phase 4: Technical Architecture (`docs/ARCHITECTURE.md`)

**Product:** Diurn (working name) — Local-First Open-Source Calendar (macOS & Windows v1)  
**Last Updated:** 2026-12-15  
**ADRs:** [`ADR-001`](adr/ADR-001-app-shell-tauri2.md) · [`ADR-002`](adr/ADR-002-local-storage-sqlite-sqlcipher-fts5.md) · [`ADR-003`](adr/ADR-003-sync-engine-and-conflict-resolution.md) · [`ADR-004`](adr/ADR-004-time-and-recurrence-jiff-rrule.md) · [`ADR-005`](adr/ADR-005-deterministic-nlp-and-byo-ai.md)

---

## 1. High-Level System Architecture

Diurn follows a **strict Core-Shell separation**: all domain logic (encrypted storage, FTS5 search, IANA time/DST math, RFC 5545 recurrence expansion, deterministic NLP parsing, provider sync adapters, outbox & conflict resolution, busy mirroring, and BYO-AI HTTP client) lives in a **pure, zero-UI Rust workspace (`crates/diurn-core`)** invoked by a **Tauri 2 desktop shell (`src-tauri`)** and rendered by a **lightweight React 19 + TypeScript UI (`src/`)**.

```text
+-----------------------------------------------------------------------------+
|  Frontend UI (React 19 + TypeScript + Vite — strict, zero `any`)            |
|  Views (Day/Week/Month/Agenda) · NLP Bar · Cmd+K · Task Rail · Inspector    |
+--------------------------------------+--------------------------------------+
                                       | Typed Tauri IPC Commands & Events
+--------------------------------------v--------------------------------------+
|  Tauri 2 Desktop Shell (src-tauri — macOS & Windows)                        |
|  - Native Window, macOS Menu Bar / Windows System Tray, Global Shortcuts    |
|  - OS Keychain (keyring crate) · Native Notifications · Auto-Updater        |
|  - Thin macOS Swift Helper (EventKit for iCloud + Apple Reminders)          |
+--------------------------------------+--------------------------------------+
                                       | Direct Rust Calls (in-process)
+--------------------------------------v--------------------------------------+
|  crates/diurn-core (Pure Rust Library — MIT, testable headless in CI)       |
|  +------------------+  +------------------+  +---------------------------+  |
|  | Storage & Search |  | Time & RRULE     |  | Deterministic NLP Engine  |  |
|  | SQLite/SQLCipher |  | jiff (IANA TZDB) |  | Rule/Grammar Parser       |  |
|  | + FTS5 + WAL     |  | + rrule (RFC5545)|  | + Optional BYO-AI Client  |  |
|  +------------------+  +------------------+  +---------------------------+  |
|  +-----------------------------------------------------------------------+  |
|  | Sync Engine, Outbox, Conflict Resolver & Busy Mirroring               |  |
|  | Adapters: Google REST v3 · MS Graph v1.0 · CalDAV (iCloud) · ICS      |  |
|  +-----------------------------------------------------------------------+  |
+-----------------------------------------------------------------------------+
```

---

## 2. Repository Layout

```text
/
├── AGENTS.md
├── CHANGELOG.md
├── Cargo.toml                         # Rust workspace root
├── package.json                       # Frontend + Tauri scripts (pnpm)
├── docs/
│   ├── DECISIONS.md
│   ├── RESEARCH.md
│   ├── PRD.md
│   ├── UX.md
│   ├── DESIGN_SYSTEM.md
│   ├── ARCHITECTURE.md
│   ├── BUILD_PLAN.md
│   └── adr/
│       ├── ADR-001-app-shell-tauri2.md
│       ├── ADR-002-local-storage-sqlite-sqlcipher-fts5.md
│       ├── ADR-003-sync-engine-and-conflict-resolution.md
│       ├── ADR-004-time-and-recurrence-jiff-rrule.md
│       └── ADR-005-deterministic-nlp-and-byo-ai.md
├── prompts/
│   └── nl_fallback_v1.toml            # Versioned BYO-AI prompt templates
├── prototype/
│   └── index.html                     # Phase 3 clickable static prototype
├── crates/
│   └── diurn-core/                    # Pure Rust domain core (MIT)
│       ├── src/
│       │   ├── lib.rs
│       │   ├── models.rs              # Strongly typed domain structs
│       │   ├── db/                    # SQLite/SQLCipher migrations, CRUD, FTS5
│       │   ├── time/                  # jiff TZDB, DST, RFC 5545 RRULE expansion
│       │   ├── nlp/                   # Deterministic offline parser + 500+ golden tests
│       │   ├── sync/                  # ProviderAdapter trait, Google, MS Graph, CalDAV, ICS, outbox, mirror
│       │   ├── tasks/                 # TaskAdapter trait, Local, Google Tasks, Todoist
│       │   ├── ai/                    # BYO-AI provider switch (Ollama/OpenAI/Anthropic/Gemini/OpenRouter)
│       │   ├── video.rs               # 50+ video conferencing link detector
│       │   └── weather.rs             # Open-Meteo free weather adapter
│       └── tests/
│           ├── golden_nlp.rs          # 500+ phrase golden dataset harness
│           ├── recurrence_props.rs    # Property-based DST/RRULE tests
│           ├── sync_harness.rs        # Fault-injected 2-device sync correctness suite
│           └── perf_100k.rs           # 100,000-event 10-year benchmark suite
├── src-tauri/                         # Tauri 2 desktop shell (macOS + Windows)
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── main.rs
│       ├── lib.rs                     # IPC command handlers, tray/menu bar, shortcuts
│       └── keychain.rs                # OS keychain secret wrapper
└── src/                               # React 19 + TypeScript UI
    ├── main.tsx
    ├── App.tsx
    ├── lib/
    │   ├── ipc.ts                     # Typed bridge to Tauri commands (with browser fallback for dev/tests)
    │   ├── types.ts                   # Shared TypeScript interfaces matching Rust serde models
    │   └── shortcuts.ts               # Platform-aware (macOS ⌘ / Windows Ctrl) keymap
    ├── styles/
    │   └── tokens.css                 # Phase 3 design system tokens
    └── components/                    # Modular UI views & overlays
```

---

## 3. Local Data Layer & Schema (`SQLite` + `SQLCipher` + `FTS5`)

- **Engine:** SQLite 3 in **WAL mode** (`journal_mode = WAL`, `synchronous = NORMAL`, `foreign_keys = ON`) with `SQLCipher` AES-256-CBC encryption at rest when `encryption` feature is enabled; 256-bit random DB key generated on first run and stored exclusively in the OS Keychain (macOS Keychain / Windows Credential Manager).
- **Full-Text Search:** `events_fts` virtual table using `FTS5` with Porter/Unicode61 tokenizer kept strictly in sync via SQLite `AFTER INSERT/UPDATE/DELETE` triggers across `title`, `description`, `location`, `attendees_text`, and linked `event_notes.markdown`.

### Core Tables
1. **`accounts`**: `id`, `provider` (`local | google | microsoft | icloud_caldav | caldav | eventkit | ics`), `email`, `display_name`, `server_url`, `custom_oauth_client_id`, `status` (`active | auth_error | rate_limited | disabled`), `last_sync_at`, `created_at`, `updated_at`. *(Zero tokens or passwords stored in SQLite — secrets live in OS Keychain keyed by `diurn:account:{id}`.)*
2. **`calendars`**: `id`, `account_id`, `remote_id`, `name`, `color_token`, `hex_color`, `timezone`, `is_primary`, `is_read_only`, `is_visible`, `ctag`, `sync_token`, `sort_order`.
3. **`events`**: `id` (UUIDv7), `calendar_id`, `remote_id`, `ical_uid`, `etag`, `title`, `description`, `location`, `video_url`, `video_provider`, `start_ts` (RFC 3339 UTC instant for timed / `YYYY-MM-DD` for all-day), `end_ts`, `start_epoch_ms` (indexed integer for < 5 ms range queries), `end_epoch_ms`, `timezone` (IANA ID or `FLOATING`), `is_all_day`, `rrule` (RFC 5545 string), `exdates_json`, `rdates_json`, `recurrence_master_id`, `recurrence_original_start`, `status` (`confirmed | tentative | cancelled`), `transparency` (`opaque | transparent`), `visibility` (`default | public | private`), `is_mirrored_shadow`, `mirror_source_event_id`, `custom_color`, `emoji_badge`, `raw_provider_json`, `local_version`, `deleted_at`, `updated_at`.
4. **`attendees`**: `id`, `event_id`, `email`, `name`, `role`, `rsvp_status` (`accepted | declined | tentative | needs_action`), `is_organizer`, `is_self`.
5. **`alarms`**: `id`, `event_id`, `trigger_minutes_before`, `action` (`notification | urgent_banner`), `fired_at`, `snoozed_until`.
6. **`event_notes`**: `event_id` (PK), `series_uid` (for recurring carry-over), `markdown`, `linked_urls_json`, `updated_at`.
7. **`tasks`**: `id`, `source` (`local | apple_reminders | google_tasks | todoist`), `remote_id`, `list_name`, `title`, `notes`, `due_ts`, `estimated_minutes`, `priority`, `status` (`todo | in_progress | done`), `scheduled_event_id` (FK to `events.id`), `updated_at`.
8. **`calendar_sets`** & **`calendar_set_members`**: Named groups (`Work`, `Personal`, custom) with shortcut slot (`1..9`) and visible calendar/task-list IDs.
9. **`mirror_rules`** & **`mirror_links`**: Source calendar → target calendar, visibility (`busy_only | custom_label | title_only`), custom label, horizon days (default 90), `last_run_at`, and 1:1 mapping (`source_event_id ↔ shadow_event_id`) to guarantee zero infinite loops.
10. **`sync_outbox`**: `id`, `account_id`, `calendar_id`, `entity_type`, `entity_id`, `op` (`create | update | delete`), `idempotency_key`, `payload_json`, `base_etag`, `attempts`, `next_retry_at`, `last_error`, `created_at`.
11. **`sync_conflicts`**: `id`, `event_id`, `local_snapshot_json`, `remote_snapshot_json`, `conflicting_fields_json`, `resolved_at`, `resolution`.
12. **`preferences`**: Key-value JSON settings (theme, density, pinned timezones, BYO-AI provider config metadata, weather location).

### Indexing Strategy (For 100k Events Budget)
- `idx_events_range (calendar_id, start_epoch_ms, end_epoch_ms) WHERE deleted_at IS NULL`
- `idx_events_recurring (calendar_id) WHERE rrule IS NOT NULL AND deleted_at IS NULL`
- `idx_events_uid (calendar_id, ical_uid)`
- `idx_outbox_pending (account_id, next_retry_at)`

---

## 4. Sync Engine Architecture (`ADR-003`)

### Unified `CalendarProvider` Trait
```rust
#[async_trait]
pub trait CalendarProvider: Send + Sync {
    fn provider_kind(&self) -> ProviderKind;
    async fn list_calendars(&self, auth: &AuthContext) -> Result<Vec<RemoteCalendar>, SyncError>;
    async fn pull_delta(&self, auth: &AuthContext, calendar: &Calendar, cursor: Option<&str>) -> Result<DeltaPage, SyncError>;
    async fn upsert_event(&self, auth: &AuthContext, calendar: &Calendar, event: &Event, base_etag: Option<&str>) -> Result<RemoteWriteResult, SyncError>;
    async fn delete_event(&self, auth: &AuthContext, calendar: &Calendar, remote_id: &str, base_etag: Option<&str>) -> Result<(), SyncError>;
}
```

### Provider-Specific Safeguards (From Phase 0 Research)
- **Google Calendar (REST v3):**
  - Incremental `events.list(syncToken=...)` with `singleEvents=false` (preserves master `RRULE` + exceptions locally!).
  - On `HTTP 410 Gone`, atomically clears `sync_token` and performs full reconciliation without deleting locally queued outbox items.
  - Respects May 2026 project quota (10k req/min & 1M/day) via adaptive jittered polling (60–300s backoff when idle), `403`/`429` truncated exponential backoff (`1s → 2s → 4s … 64s + jitter`), and first-class **BYO Google Cloud OAuth Client ID**.
- **Microsoft 365 / Outlook (Microsoft Graph v1.0):**
  - Uses `/me/calendars/{id}/calendarView/delta` with `Prefer: outlook.timezone="UTC", IdType="ImmutableId"`.
  - **2026 Infinite Loop Circuit Breaker:** Tracks a `HashSet<u64>` of sorted event-ID hashes per page during delta pagination; if two consecutive pages return identical ID fingerprints or page count exceeds 250 without `@odata.deltaLink`, aborts delta loop cleanly and falls back to bounded `calendarView` paging.
  - Handles `syncStateNotFound` / `410 Gone` via clean full-window reset. Zero EWS code.
- **Apple iCloud & Generic CalDAV:**
  - RFC 4791 + RFC 6578 `sync-collection` (falling back to `PROPFIND getctag` + `ETag` diff if server lacks RFC 6578).
  - Writes use `If-Match: <etag>` (or `If-None-Match: *` for new creates) to guarantee atomic optimistic concurrency.
  - On macOS, native EventKit adapter is offered as an instant zero-password option for iCloud + Apple Reminders.
- **Read-Only ICS / Webcal:** Conditional HTTP GET (`If-None-Match` / `If-Modified-Since`), RFC 5545 parsing, local mirror replace inside a single SQLite transaction.

### Conflict Resolution & Idempotency
1. Every local edit writes optimistically to `events` AND appends an entry to `sync_outbox` with a deterministic `idempotency_key` (UUIDv7) and `base_etag` inside the **same SQLite transaction**.
2. On sync push, if remote returns `412 Precondition Failed` / `409 Conflict`:
   - Fetch latest remote event and perform **3-way field-level merge** against the stored `raw_provider_json` base snapshot.
   - If local changed `location` and remote changed `start_ts` → **non-overlapping fields auto-merge cleanly** with zero user interruption!
   - If both changed the *same* field (e.g., both moved `start_ts` differently) → **park in `sync_conflicts`** and surface the non-blocking Conflict Resolver UI (`Keep Local` / `Keep Remote` / `Keep Both`). **Data is never silently lost.**

---

## 5. Time & Recurrence Engine (`ADR-004`)

- **IANA Time Zones (`jiff` v1+):** Every timed event stores `(start_ts, end_ts, timezone)`. Floating events (e.g., `"Take vitamins 8am"` regardless of travel) store `timezone = "FLOATING"` and project into the user's current display timezone. All-day events store calendar dates (`YYYY-MM-DD`) and never shift by +/- 1 day across timezone boundaries.
- **DST Edge Cases:**
  - Spring-forward gap (e.g., `2026-03-08 02:30 America/New_York` does not exist): resolved deterministically using `jiff::tz::Disambiguation::Compatible` (shifts forward by gap duration, matching RFC 5545 / Google / Apple behavior).
  - Fall-back fold (e.g., `2026-11-01 01:30 America/New_York` occurs twice): chooses first occurrence deterministically.
- **Recurrence (`rrule` crate):** Master events store RFC 5545 `RRULE`, `EXDATE`, `RDATE`. Range queries expand occurrences on the fly within `[window_start, window_end]` (with hard anti-DoS iteration caps), then apply `EXDATE` removals and merge overridden exception rows (`recurrence_master_id`, `recurrence_original_start`).
  - **"This and following" split:** Truncates original master's `RRULE` with `UNTIL = (split_instant - 1s)` and inserts a new master series starting at `split_instant` inside one atomic transaction.

---

## 6. Deterministic Offline NLP & Optional BYO-AI (`ADR-005`)

- **Layer 1 (Always On, 100% Offline, < 5 ms):** Pure Rust deterministic parser (`crates/diurn-core/src/nlp/`) running a staged token pipeline:
  1. Prefix & mode detection (`todo:`, `task:`, `remind me to`).
  2. Explicit metadata extraction: `/Calendar` or `#Calendar`, `remind 10m / 1h before`, video keywords (`on Zoom`, `Google Meet`, `Teams`, `Webex`, `Jitsi`), attendees (`with Priya, dev@co.com`), location (`at Third Wave Koramangala`).
  3. Recurrence grammar (`every day`, `every weekday`, `every other Tuesday until March`, `every 2 weeks on Mon, Wed`, `monthly on the 15th`).
  4. Date & time parser supporting ISO (`2026-12-20`), US (`12/20`), UK/Indian (`20/12`, `15th Aug`), relative (`today`, `tmrw`, `day after tomorrow`, `next Thu`, `this Fri`, `in 3 days`, `end of week`), times & ranges (`3pm-4pm`, `15:00 to 16:30`, `half past 4`, `quarter to 6`, `noon`, `EOD`, `morning`, `evening`), durations (`for 45m`, `for 1.5 hrs`), and explicit timezones (`IST`, `PST`, `EST`, `GMT`, `UTC`, `CET`, `SGT`, `JST`).
  5. Remaining unconsumed spans assemble cleanly into `title`, while every extracted span records `(start_byte, end_byte, kind, confidence, alternatives)` so the UI can highlight tokens and let users dismiss false positives with 1 click.
- **Layer 2 (Strictly Opt-In BYO-AI):** Unified `AiProvider` trait supporting **Ollama**, **LM Studio**, **any OpenAI-compatible URL**, **OpenAI**, **Anthropic**, **Gemini**, and **OpenRouter**. Uses versioned prompts from `prompts/nl_fallback_v1.toml`, strict 8-second timeout, JSON schema validation, and hard token/cost guardrails. Core calendar & NLP never require AI.

---

## 7. Security & Privacy Threat Model

| Threat | Mitigation |
| :--- | :--- |
| Local disk theft / unencrypted calendar leaks | SQLCipher AES-256 encryption at rest; 256-bit key stored exclusively in macOS Keychain / Windows Credential Manager (`keyring` crate). |
| Secret leakage in logs or crash dumps | Custom `SecretString` wrapper redacting `Debug`/`Display`; structured logging strips `Authorization`, OAuth tokens, and event PII by default. |
| Malicious ICS / event HTML XSS | Strict Tauri CSP (`default-src 'self'`); event descriptions & Markdown notes rendered through strict sanitizer; external URLs opened via allowlisted OS shell handler (`https://`, `zoommtg://`, `msteams://`). |
| Supply-chain / copyleft contamination | `Cargo.lock` + `pnpm-lock.yaml` pinned; CI runs `cargo-audit` and `cargo-deny` (forbidding GPL/AGPL/LGPL/MPL without explicit founder override). |
| Telemetry & silent network calls | Zero analytics by default; Open-Meteo weather and BYO-AI are strictly opt-in; zero founder servers contacted except optional user-triggered GitHub Release update check. |

---

## 8. Performance Budgets & Verification Targets

Measured automatically in CI on a seeded **100,000-event / 10-year SQLite database**:

| Operation | Budget | Implementation Mechanism |
| :--- | :--- | :--- |
| Cold start (launch → interactive Week grid) | **< 1,000 ms** | Native Tauri 2 binary (~10 MB), SQLite WAL open (< 5 ms), lazy non-visible panel mount |
| View switch (Day ↔ Week ↔ Month ↔ Agenda) | **< 50 ms** | Indexed epoch range query + on-demand recurrence expansion strictly for visible window |
| Full-text search (`FTS5` over 100k events) | **< 16–50 ms** | Dedicated `events_fts` virtual table returning top 50 ranked hits |
| Grid scroll & drag-resize | **60 / 120 fps** | GPU-composited CSS transforms, zero React re-renders of non-moving events |
| Idle RAM footprint | **< 150 MB** | Native system WebView (WKWebView on macOS, WebView2 on Windows) + lean Rust core |

---

## 9. Build, Signing, Notarization & Release Pipeline

- **CI (GitHub Actions on every push):** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (unit + 500-phrase NLP golden set + recurrence property tests + fault-injected sync harness + 100k perf benchmark), `pnpm tsc --noEmit`, `pnpm test`, `pnpm build`.
- **Release (Tag `v*`):**
  - **macOS:** Universal binary (`aarch64-apple-darwin` + `x86_64-apple-darwin`), hardened runtime, Developer ID code signing, Apple `notarytool` notarization, `.dmg` + **Homebrew Cask** formula update.
  - **Windows:** `x86_64-pc-windows-msvc` NSIS + MSI installers, Authenticode signing (Azure Trusted Signing / EV cert), **WinGet** manifest.
  - **Auto-Updates:** Tauri Updater plugin consuming Ed25519-signed `latest.json` hosted directly on **GitHub Releases** (zero founder server cost!).

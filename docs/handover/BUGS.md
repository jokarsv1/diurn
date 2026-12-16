# Known Bugs, Quality & Technical Debt (`docs/handover/BUGS.md`)

> Verified by live code inspection and command execution on **2026-12-16** at commit `b227974`. Nothing has been glossed over.

---

## 1. Known Bugs & Launch Blockers

### BUG-01 — UI is disconnected from SQLite / Rust core (hardcoded demo state)
- **Severity:** `blocker`
- **Steps to reproduce:** Launch the Tauri desktop shell (or React app), create/edit/delete an event or change settings, and reload/restart the app.
- **Expected behaviour:** Events, tasks, calendars, notes, and settings hydrate from `diurn.sqlite3` via `bootstrap` / `query_occurrences` and persist across restarts.
- **Actual behaviour:** `src/App.tsx:220` calls `void invokeTauri('bootstrap').catch(() => {});` and **discards the return value**. The UI renders static `INITIAL_EVENTS`, `INITIAL_TASKS`, `INITIAL_CALENDARS`, and hardcoded `DAYS` (Dec 14–20, 2026). Only `create_from_nlp` and `run_busy_mirroring` are fired (fire-and-forget); edits, deletes, conflict resolution, imports, notes, tasks, and preferences never invoke their Tauri IPC commands.
- **Suspected cause:** React UI was built first with browser-previewable state so it could be previewed and Vitest-tested on a Linux VM without a Tauri WebView runtime; live state hydration was never completed.
- **Files involved:** `src/App.tsx:33-81,219-224,274-455`, `src/lib/ipc.ts`, `src-tauri/src/lib.rs:48-387`.
- **Status:** Open.

### BUG-02 — Tauri desktop shell (`src-tauri`) has never been compiled on macOS/Windows and lacks app icons & CLI dep
- **Severity:** `blocker`
- **Steps to reproduce:** Run `cd src-tauri && cargo check` on Linux (fails: missing `glib-2.0`), or run `pnpm tauri:build` (fails: `@tauri-apps/cli` is not in `package.json`, and `src-tauri/icons/` does not exist).
- **Expected behaviour:** `pnpm tauri:build` compiles cleanly into signed macOS `.dmg`/`.app` and Windows `.exe`/`.msi` installers.
- **Actual behaviour:** `Cargo.toml:5-7` excludes `src-tauri` from the workspace. `src-tauri/icons/` does not exist, `src-tauri/tauri.conf.json` has no `bundle.icon` array, `package.json` omits `@tauri-apps/cli`, and `src-tauri` compilation on macOS/Windows is **UNVERIFIED**.
- **Suspected cause:** Developed inside a headless Ubuntu 24.04 container without `libwebkit2gtk-4.1-dev`, `libglib2.0-dev`, or macOS/Windows toolchains.
- **Files involved:** `Cargo.toml`, `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`.
- **Status:** Open.

### BUG-03 — No OAuth 2.0 PKCE sign-in, token refresh, or background sync loop
- **Severity:** `blocker`
- **Steps to reproduce:** Open Onboarding Step 2 or Settings → Accounts and click `Connect` on Google Calendar, Outlook, or iCloud.
- **Expected behaviour:** Browser OAuth PKCE flow (or iCloud App-Specific Password prompt) authenticates the user, saves tokens to OS Keychain, and triggers `SyncEngine::sync_calendar` periodically.
- **Actual behaviour:** Clicking `Connect` only toggles `provider.connected` boolean in React state. Neither `diurn-core` nor `src-tauri` implements OAuth authorization URLs, loopback redirect handling, token refresh, or a background sync loop; `SyncEngine::sync_calendar` is never called by `src-tauri/src/lib.rs`.
- **Suspected cause:** Sync adapters (`crates/diurn-core/src/sync/mod.rs`) were implemented and verified against mocks before registering Google Cloud / Microsoft Entra OAuth apps.
- **Files involved:** `crates/diurn-core/src/sync/mod.rs`, `src-tauri/src/lib.rs`, `src/components/SettingsModal.tsx:151-156`, `src/components/OnboardingWizard.tsx:232-238`.
- **Status:** Open.

### BUG-04 — Polar.sh checkout link is a placeholder and license/trial enforcement is client-side only
- **Severity:** `blocker`
- **Steps to reproduce:** Click `✨ 15-day trial · $10/yr` in the app top bar (or `Buy now · $10/yr` on the website). Paste any 8-character string (e.g. `12345678`) into the Polar license key box and click `Activate`.
- **Expected behaviour:** Checkout opens a real Diurn Polar.sh product checkout link with `FIRST100` (50% off, max 100 redemptions); license activation validates and activates the key via `POST https://api.polar.sh/v1/customer-portal/license-keys/validate` & `/activate`; expired trials lock or gate access.
- **Actual behaviour:** Checkout points to generic `https://polar.sh/checkout/?discount_code=FIRST100`. Any string `>= 8` chars unlocks `"licensed"` state locally without network validation. Trial start date is stored in `window.localStorage['diurn_trial_v1']` (trivially clearable) and never gates features at Day 15. Also `src-tauri/tauri.conf.json:26` CSP `connect-src` does not allow `https://api.polar.sh` (must be called from Rust or added to CSP).
- **Suspected cause:** Polar.sh account/product has not been created by the founder yet.
- **Files involved:** `src/components/TrialLicenseModal.tsx:16-56`, `src/App.tsx:166-179,1712-1747`, `website/index.html:689-696`, `website/app.js:260-266`, `src-tauri/tauri.conf.json:26`.
- **Status:** Open.

### BUG-05 — Database encryption (`SQLCipher`) is disabled by default and DB key uses low-entropy UUID v7
- **Severity:** `major`
- **Steps to reproduce:** Inspect `crates/diurn-core/Cargo.toml:9` (`default = ["sqlite-bundled"]`), `src-tauri/Cargo.toml:16`, and `crates/diurn-core/src/db/mod.rs:39-49`.
- **Expected behaviour:** `diurn.sqlite3` is encrypted at rest with SQLCipher using a 256-bit CSPRNG key (`OsRng`) stored in OS Keychain.
- **Actual behaviour:** Because `sqlcipher` feature is not enabled in `src-tauri/Cargo.toml`, `CalendarStore::configure` ignores `encryption_key` (`let _ = key;`), leaving `diurn.sqlite3` in plaintext! Additionally, `src-tauri/src/keychain.rs:39` builds the key from two `Uuid::now_v7()` calls (which embed a 48-bit timestamp + fixed version/variant bits, yielding weak entropy compared to `getrandom` / `OsRng`).
- **Suspected cause:** Bundled OpenSSL/SQLCipher compilation was deferred behind an optional Cargo feature flag for faster dev builds.
- **Files involved:** `crates/diurn-core/Cargo.toml:8-11`, `crates/diurn-core/src/db/mod.rs:38-49`, `src-tauri/Cargo.toml:16`, `src-tauri/src/keychain.rs:35-42`.
- **Status:** Open.

### BUG-06 — CalDAV discovery stub, missing deletion tombstones, broken 412 conflict mapping & UTC-forced ICS datetimes
- **Severity:** `major`
- **Steps to reproduce:** Read `crates/diurn-core/src/sync/mod.rs:1250-1542`.
- **Expected behaviour:** CalDAV discovers all user calendars via `PROPFIND`, processes 404 tombstones in `sync-collection` responses, maps HTTP 412 to `SyncError::Conflict` (triggering 3-way merge), and preserves `TZID` on `DTSTART`/`DTEND`.
- **Actual behaviour:**
  1. `CalDavAdapter::list_calendars` (`:1250`) returns 1 hardcoded calendar without calling the server.
  2. `CalDavAdapter::pull_delta` (`:1358`) always returns `deleted_remote_ids: vec![]` (remote deletions on iCloud/CalDAV are never removed locally!).
  3. `CalDavAdapter::upsert_event` (`:1399`) returns `SyncError::Provider("CalDAV ETag mismatch (412)")` instead of fetching remote event and returning `SyncError::Conflict`, so 3-way merge never runs for CalDAV.
  4. `parse_ics_dt` (`:1470-1490`) blindly appends `Z` (UTC) to any 15-char `YYYYMMDDTHHMMSS` timestamp, corrupting local/TZID event times by the user's UTC offset!
- **Suspected cause:** Initial CalDAV implementation prioritized the RFC 6578 wire format skeleton without a live `vdirsyncer-devkit` / iCloud integration test.
- **Files involved:** `crates/diurn-core/src/sync/mod.rs:1250-1542`, `crates/diurn-core/src/migration.rs` (check `parse_ics` reuse).
- **Status:** Open.

### BUG-07 — `perf_100k` integration test is flaky in debug builds under CPU load (failed at 67.12 ms vs 50 ms budget)
- **Severity:** `major`
- **Steps to reproduce:** Run `cargo test --workspace` concurrently with another CPU-heavy process (observed on 2026-12-16 while `pnpm test` ran in parallel: `Range query 67.12ms exceeded 50ms budget`).
- **Expected behaviour:** Performance test runs reliably in CI (either compiled in `--release` mode or with realistic debug thresholds).
- **Actual behaviour:** `.github/workflows/ci.yml:27` runs `cargo test --workspace` in **unoptimized debug mode**, where 100k range query takes ~35 ms idle and ~67 ms under contention (vs **13.91 ms** in `--release` mode!).
- **Suspected cause:** Hard 50 ms assertion on unoptimized debug SQLite row deserialization in `crates/diurn-core/tests/perf_100k.rs:100`.
- **Files involved:** `crates/diurn-core/tests/perf_100k.rs:95-102`, `.github/workflows/ci.yml:27`.
- **Status:** Open (reproduced live during this handover audit).

### BUG-08 — CI workflows pin `pnpm` v10 while lockfile was generated with `pnpm` v12
- **Severity:** `major`
- **Steps to reproduce:** Inspect `pnpm --version` (`12.21.0`), `pnpm-workspace.yaml`, and `.github/workflows/ci.yml:36,58` & `release.yml:29` (`version: 10`).
- **Expected behaviour:** CI uses the same `pnpm` major version as local development (`12`) so `pnpm install --frozen-lockfile` succeeds deterministically.
- **Actual behaviour:** CI pins `pnpm` 10 (`ci.yml` falls back via `|| pnpm install`, `release.yml` runs `pnpm install` which may fail or warn on pnpm v12 `pnpm-workspace.yaml` `allowBuilds` syntax).
- **Suspected cause:** Local VM shipped with pnpm 12.21.0 while workflow YAML used standard pnpm 10 template.
- **Files involved:** `.github/workflows/ci.yml:34-36,56-58`, `.github/workflows/release.yml:27-29`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`.
- **Status:** Open.

### BUG-09 — Tauri tray `"Quick Add Event"` item is a no-op and global shortcuts plugin is never registered
- **Severity:** `minor`
- **Steps to reproduce:** Inspect `src-tauri/src/lib.rs:458-495`.
- **Expected behaviour:** Clicking `"Quick Add Event"` in the tray focuses the window and triggers the NLP input bar; `Cmd/Ctrl+Shift+N` works globally.
- **Actual behaviour:** `"quick_add"` falls through to `_ => {}` at line 492; `tauri-plugin-global-shortcut` in `src-tauri/Cargo.toml:22` is never initialized with `.plugin(...)`.
- **Files involved:** `src-tauri/src/lib.rs:458-495`, `src-tauri/Cargo.toml:22`.
- **Status:** Open.

### BUG-10 — `Mod+Shift+J` ("Join Next Call") shows stale hardcoded toast instead of launching video URL
- **Severity:** `minor`
- **Steps to reproduce:** Press `Cmd/Ctrl+Shift+J` in the desktop app UI.
- **Expected behaviour:** Detects the next upcoming event with a video link and opens its Zoom/Meet/Teams URL via `tauri-plugin-opener`.
- **Actual behaviour:** Shows hardcoded toast `"Launching Zoom deep link for Product Architecture Review..."` (stale event name from before copy polish) and opens nothing.
- **Files involved:** `src/App.tsx:481-485`.
- **Status:** Open.

### BUG-11 — Command Palette timezone converter only works for `PST to IST` and ignores DST
- **Severity:** `minor`
- **Steps to reproduce:** Press `Cmd/Ctrl+K` and type `2pm EST to GMT` or `9am GMT to IST`.
- **Expected behaviour:** Converts arbitrary IANA/abbreviated timezone pairs using DST-aware `jiff` math.
- **Actual behaviour:** Regex in `src/App.tsx:529` hardcodes `pst (to|in) ist` with a fixed `+13.5h` offset (wrong during US Daylight Saving Time `PDT`, which is `+12.5h`!). Similarly `fmtPstHour` at `src/App.tsx:91-94` hardcodes `-13.5h`.
- **Files involved:** `src/App.tsx:91-94,529-539`.
- **Status:** Open.

### BUG-12 — Settings → Optional AI "Store Key" discards the entered API key
- **Severity:** `minor`
- **Steps to reproduce:** Open Settings → Optional AI → select OpenAI/Claude/Gemini → paste an API key → click `Store Key`.
- **Expected behaviour:** Persists the key securely to OS Keychain via `save_account_secret` IPC.
- **Actual behaviour:** `src/components/SettingsModal.tsx:380-383` sets `apiKeySet: true` in React state and clears `apiKeyDraft` without sending the key anywhere.
- **Files involved:** `src/components/SettingsModal.tsx:379-385`.
- **Status:** Open.

### BUG-13 — Todoist adapter targets deprecated REST v2 endpoint
- **Severity:** `minor`
- **Steps to reproduce:** Inspect `crates/diurn-core/src/tasks/mod.rs:34`.
- **Expected behaviour:** Uses Todoist's current unified API v1 (`https://api.todoist.com/api/v1`).
- **Actual behaviour:** Hardcodes `https://api.todoist.com/rest/v2` (deprecated by Todoist in 2025/2026) and is untested against live Todoist.
- **Files involved:** `crates/diurn-core/src/tasks/mod.rs:24-106`.
- **Status:** Open.

### BUG-14 — Website download links point to non-existent GitHub repo `jokarsv1/diurn/releases`
- **Severity:** `minor` (until repo is created & first release tagged)
- **Steps to reproduce:** Open `website/index.html`, click `15-day free trial`, submit email, click `Download for Mac` or `Download for Windows`.
- **Expected behaviour:** Downloads signed `.dmg` or `.exe` release binaries.
- **Actual behaviour:** Links to `https://github.com/jokarsv1/diurn/releases`, which does not exist yet (no GitHub remote created or pushed).
- **Files involved:** `website/index.html:649-650`.
- **Status:** Open.

### BUG-15 — `Escape` key does not close `TrialLicenseModal`
- **Severity:** `minor`
- **Steps to reproduce:** Click `✨ 15-day trial · $10/yr` in the app top bar, then press `Escape`.
- **Expected behaviour:** Modal closes on `Escape` (consistent with all other modals).
- **Actual behaviour:** `setTrialModalOpen(false)` was omitted from the `Escape` handler in `src/App.tsx:496-505`.
- **Files involved:** `src/App.tsx:496-505`.
- **Status:** Open.

---

## 2. Suspected Edge-Case Risks (Sync, Data Loss, Duplicates, Timezones, Recurrence)

| Risk Area | Details & Files |
| :--- | :--- |
| **Recurrence exceptions in `time/mod.rs`** | `expand_events_in_window` (`crates/diurn-core/src/time/mod.rs`) expands RFC 5545 `RRULE` via `rrule` crate and respects `exdates` and `recurrence_master_id`/`recurrence_original_start` overrides, **but** UI has zero UI for creating/editing recurring exceptions (`this event only` vs `this and following` vs `all events`), and `GoogleCalendarAdapter` / `MicrosoftGraphAdapter` recurrence override field mapping has never been tested against live Google/Exchange recurring exception payloads. |
| **CalDAV `TZID` time shift** | `parse_ics_dt` in `crates/diurn-core/src/sync/mod.rs:1470` ignores `TZID=` parameters and forces `"Z"` UTC, which will shift imported/synced CalDAV events by hours for non-UTC users. |
| **Duplicate events on CalDAV/ICS re-sync** | `CalDavAdapter::parse_ics` sets `id: String::new()` (`sync/mod.rs:1501`); `SyncEngine::sync_calendar` matches existing events by `remote_id`, but if a CalDAV server returns a different `href` vs `UID` (in `CalDavAdapter`, `remote_id` is set to `UID` during pull at `:1503` but to `target_url` during push at `:1409`!), **pushing a new event and then pulling it back could create a duplicate!** Needs unification on `ical_uid` + canonical CalDAV `href`. |
| **Duplicate/stale mirrors on offline clock skew** | `SyncEngine::run_busy_mirroring` relies on local system clock `now_ms` and only mirrors while the desktop app is running (no background daemon when laptop sleeps). |
| **Schema migrations** | `crates/diurn-core/src/db/mod.rs:62-65` only executes `CREATE TABLE IF NOT EXISTS` (`SCHEMA_V1`); there is no `PRAGMA user_version` or ordered migration runner, so future `ALTER TABLE` changes will require adding a proper migration framework before shipping v1.0. |
| **Unbounded `sync_outbox` retries** | `SyncEngine::sync_calendar` increments `attempts` and applies exponential backoff up to 64s, but never parks permanently failing outbox entries (e.g., HTTP 400 malformed payload) into a dead-letter state — a permanently rejected event will block the rest of that calendar's outbox loop on every sync cycle. |

---

## 3. Test Suite Results & Coverage Gaps (Live Run 2026-12-16)

| Suite / Command | Result | Exact Measured Output |
| :--- | :---: | :--- |
| `cargo fmt --all -- --check` | **PASS** | 0 formatting diffs |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** | 0 warnings |
| `cargo test --workspace --lib` | **PASS (4/4)** | AI prompt load, disabled AI zero-network, video link detection |
| `cargo test --workspace --test golden_nlp -- --nocapture` | **PASS (2/2)** | **520/520 (100.00%)**, avg `0.835 ms/phrase` (budget `< 5 ms`) |
| `cargo test --workspace --test migration_guardrails_travel` | **PASS (4/4)** | ICS/CSV preview/dedupe/undo/export, guardrails, travel parser |
| `cargo test --workspace --test qa_edge_cases` | **PASS (8/8)** | Leap year Feb 29, IST/NPT/CHAST offsets, FTS5 SQLi/Unicode, secret redaction, conflict lifecycle |
| `cargo test --workspace --test recurrence_props` | **PASS (6/6)** | DST spring-forward/fall-back, EXDATE/overrides, `"this and following"`, floating/all-day, proptest daily counts |
| `cargo test --workspace --test sync_harness` | **PASS (4/4)** | 2-device concurrent offline merge/conflicts, 410/429 recovery, Graph loop fingerprint, Busy Mirroring loop guard |
| `cargo test --workspace --test perf_100k -- --nocapture` (debug, concurrent) | **FAIL (0/1)** | 7-day range query `67.12 ms` > `50 ms` budget under parallel CPU load |
| `cargo test --workspace --test perf_100k -- --nocapture` (debug, solo) | **PASS (1/1)** | 7-day range query `34.79 ms`, FTS5 `1.12 ms` |
| `cargo test --workspace --release --test perf_100k -- --nocapture` | **PASS (1/1)** | Seeded 100k events in `5.12 s`; 7-day range query **`13.91 ms`**; FTS5 **`0.45 ms`** |
| `pnpm typecheck` (`tsc --noEmit`) | **PASS** | 0 errors |
| `pnpm test` (`vitest run`) | **PASS (11/11)** | All 11 React UI/onboarding/import/guardrails/travel/trial tests pass |
| `pnpm build` (`tsc --noEmit && vite build`) | **PASS** | Clean bundle (`dist/assets/index-*.js`: `310.61 kB` / `94.42 kB` gzip) |
| `cd src-tauri && cargo check --all-targets` (on Ubuntu 24.04 VM) | **FAIL** | Missing `glib-2.0.pc` (WebKitGTK/GLib dev headers absent on Linux VM; **UNVERIFIED** on macOS & Windows) |

### Coverage Gaps
- **Zero live API integration tests** for Google Calendar, Microsoft Graph, iCloud CalDAV, Todoist, Open-Meteo, BYO-AI providers, or Polar.sh.
- **Zero `src-tauri` Rust tests** (none of the 25 IPC commands or `keychain.rs` have unit/integration tests).
- **Zero end-to-end Playwright/WebDriver tests** against a real compiled Tauri desktop binary.
- **Zero automated tests** for `website/` HTML/CSS/JS or SEO metadata.
- **Zero SQLCipher build/encryption tests** (`--features sqlcipher` has never been compiled or tested).

---

## 4. Technical Debt, Hardcoded Values, Dead Code & Duplication

1. **Duplicated business logic between Rust and TypeScript:**
   - Offline NLP is implemented twice: `crates/diurn-core/src/nlp/mod.rs` (1,271 lines, authoritative) AND `src/lib/ipc.ts` (`parseNlpLocal`, 140 lines, simplified subset).
   - ICS/CSV import, guardrails, and travel parsing are implemented twice: `crates/diurn-core/src/{migration,guardrails,travel}.rs` AND `src/lib/migration.ts` (361 lines).
   - **Action:** Once UI is hydrated from Tauri IPC, deprecate or clearly gate the JS copies strictly for browser-only demo mode.
2. **Hardcoded dates & times in `src/App.tsx`:**
   - `DAYS` hardcoded to `Dec 14–20, 2026` (`src/App.tsx:33-41`); header hardcoded `"December 2026"` (`:568`); Today shortcut hardcoded `"Tue, Dec 15, 2026"` (`:520`); menu-bar countdown hardcoded `"⏱ 2m"` (`:627`); timezone gutter hardcoded `IST` and `PST` (`-13.5h`).
3. **Hardcoded placeholder URLs:**
   - Polar checkout: `https://polar.sh/checkout/?discount_code=FIRST100` (`src/components/TrialLicenseModal.tsx:16`, `website/index.html:689`, `website/app.js:262`).
   - GitHub repo/releases: `https://github.com/jokarsv1/diurn/releases` (`website/index.html:649-650`).
4. **Dead / unwired code:**
   - `src-tauri/src/lib.rs`: 22 of 25 Tauri commands are never invoked by `src/App.tsx`.
   - `src-tauri/src/keychain.rs`: `delete_secret` is never called (`get_secret` only called by `get_or_create_db_key`).
   - `crates/diurn-core/src/weather.rs`, `crates/diurn-core/src/ai/mod.rs`, `crates/diurn-core/src/tasks/mod.rs` (`TodoistAdapter`), and `crates/diurn-core/src/sync/mod.rs` (`GoogleCalendarAdapter`, `MicrosoftGraphAdapter`, `CalDavAdapter`, `SyncEngine::sync_calendar`) are never wired into `src-tauri/src/lib.rs`.
   - `prototype/index.html` (943 lines) is an early Phase 3 static clickable mockup superseded by `src/` and `website/`.
5. **Stale documentation drift:**
   - `AGENTS.md`, `README.md`, `docs/PRD.md`, `LICENSE`, `package.json`, `Cargo.toml`, and `src-tauri/Cargo.toml` still describe Diurn as `"MIT open-source core"` with free core / optional Pro, whereas the founder's latest decisions (`D-015` and `D-016` in `docs/DECISIONS.md`) changed the business model to **paid-only (\$20/yr, \$10/yr for first 100 users, 15-day email free trial via Polar.sh)**.

---

## 5. Build & Linter Warnings

- **Rust (`cargo clippy --workspace --all-targets -- -D warnings`):** **0 warnings**.
- **TypeScript (`tsc --noEmit`):** **0 errors, 0 warnings**.
- **Vite (`vite build`):** **0 warnings** (`dist/assets/index-*.js` is `310.61 kB`, under the 500 kB chunk warning threshold).
- **`src-tauri` (`cargo check`):** Not linted/compiled yet due to missing Linux WebKitGTK/GLib libraries; may produce `dead_code` warnings for `keychain::delete_secret` on first macOS/Windows compile.

---

## 6. TODO / FIXME / HACK / XXX Summary

See [`TODO_SCAN.md`](./TODO_SCAN.md) for the full scan. There are **0 literal `TODO`/`FIXME`/`HACK`/`XXX` comments** in application code (all case-insensitive `todo` hits are feature strings like `"todo:"` task prefixes or SQLite default status `'todo'`).

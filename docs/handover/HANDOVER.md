# Diurn — Complete Engineering & Product Handover (`docs/handover/HANDOVER.md`)

> **Prepared:** 2026-12-16 · **Commit:** `b227974` · **Branch:** `main`  
> **Audience:** Incoming engineering & product partner taking over launch-readiness review, bug fixing, live integrations, SEO, and launch.  
> **Supporting dossiers in `docs/handover/`:** [`FEATURES.md`](./FEATURES.md) · [`BUGS.md`](./BUGS.md) · [`DECISIONS.md`](./DECISIONS.md) · [`HISTORY.md`](./HISTORY.md) · [`TODO_SCAN.md`](./TODO_SCAN.md) · Combined single-file bundle: [`../../HANDOVER_FULL.md`](../../HANDOVER_FULL.md).

---

## A. Overview

- **App Name:** **Diurn** *(working name selected from Phase 0 clean shortlist; domain & trademark NOT yet purchased/locked by founder)*
- **Website Name & Domain:** **Diurn** (`website/` in this monorepo). **Domain:** Not purchased yet (`NONE` / pending). Target placeholder GitHub Pages URL: `https://jokarsv1.github.io/diurn/` (not live yet because no GitHub remote exists).
- **One-line Description:** A fast, private, local-first desktop calendar for macOS and Windows with offline plain-English quick-add, direct Google/Outlook/iCloud sync, private cross-calendar Busy Mirroring, Focus Guardrails, and offline travel card parsing — **\$20/year** (**\$10/year** 50% off for the first 100 users) after a **15-day email free trial**.
- **Target Audience & Problems Solved:** Everyday busy people, founders, remote managers, freelancers, and students juggling multiple work + personal calendars who are tired of paying **\$57–\$180/year** for Fantastical/Morgen, dealing with Notion Calendar's weak offline & plain-English entry, or suffering double-bookings because Apple/Google Calendar won't privately block work time for personal events without leaking titles.
- **Current State (Candid Summary):** **The Rust domain core (`crates/diurn-core`) is solid, fast, and heavily tested** (SQLite WAL/FTS5, `jiff` IANA timezones, `rrule` RFC 5545 recurrence, 520/520 deterministic offline NLP at ~0.5–0.8 ms, mock-verified 2-device sync + Busy Mirroring, ICS/CSV migration, Focus Guardrails, offline Travel Parser; `13.91 ms` 7-day range query & `0.45 ms` FTS5 search on 100k events in release mode). **However, this is NOT launch-ready yet:** (1) `src-tauri/` has **never been compiled on macOS or Windows** and lacks app icons, signing, notarization, and `@tauri-apps/cli`; (2) the React UI (`src/App.tsx`) currently runs on **hardcoded demo state (Dec 14–20, 2026)** and discards the Tauri `bootstrap` payload instead of hydrating from SQLite; (3) **no live OAuth 2.0 PKCE login, token refresh, Apple EventKit bridge, or background sync loop exists**; and (4) **Polar.sh checkout & 15-day trial enforcement are UI placeholders** (no real Polar product/checkout URL or API key validation yet). The static marketing website (`website/`) is visually polished with 4 bespoke 3D illustrations and interactive modals, but has **no SEO metadata/sitemap/robots/OG tags** and links to uncreated GitHub Releases & Polar checkout URLs.
- **Platforms Supported Today & Roadmap:**
  - **Designed for v1.0:** **macOS 13.0+** (Apple Silicon `aarch64-apple-darwin` & Intel `x86_64-apple-darwin`, configured in `src-tauri/tauri.conf.json:34-36` & `.github/workflows/release.yml:18-21`) and **Windows 10/11** (`x64` / `ARM64`, NSIS/MSI + WebView2 bootstrapper). **Actual native build status today: UNVERIFIED** (developed on Linux container only).
  - **Planned later (Not started):** Linux (`.deb`/AppImage/Flatpak) in v1.1; iOS, Android, Apple Watch, macOS Widgets & Siri/App Intents in v2.0.

---

## B. Repos, Setup & How to Run

### 1. Repository Locations & Git Status
- **Monorepo (App + Rust Core + Tauri Shell + Marketing Website + Docs):**
  - Local folder path: `/home/antigravity`
  - Git remote URLs: **None** (`git remote -v` is empty — no GitHub repo created yet; see Section 3 / final handover output for exact push status).
  - Current branch: `main`
  - Latest code commit before handover docs: `b227974` (`2026-12-16`, `"feat: update pricing to $20/yr ($10/yr for first 100 users)"`)
  - Clean working tree: Yes (only sandbox-mounted `upload/` symlink and handover docs added).
  - Website repo: **Not separate** — lives in `/home/antigravity/website/` and deploys via `.github/workflows/pages.yml`.

### 2. Folder Tree (2–3 Levels)

```text
/home/antigravity/
├── AGENTS.md                        # Agent rules, principles, quality bar & DoD (note: still reflects MIT/free-core era)
├── CHANGELOG.md                     # v0.1.0 release changelog (Keep a Changelog format)
├── Cargo.toml                       # Rust workspace (members: crates/diurn-core; excludes src-tauri)
├── Cargo.lock                       # Locked Rust dependencies (206 crates)
├── HANDOVER_FULL.md                 # Single combined handover file (this dossier + all supporting files)
├── LICENSE                          # MIT License (NEEDS FOUNDER DECISION if moving to private/paid-only)
├── README.md                        # Quickstart & benchmarks overview (needs sync with $20/$10 paid model)
├── index.html                       # Vite entry HTML for React desktop app
├── package.json                     # Frontend scripts & React 19 / Vite 6 / Vitest 3 dependencies
├── pnpm-lock.yaml                   # pnpm v12 lockfile
├── pnpm-workspace.yaml              # pnpm v12 build script allow-list (esbuild)
├── tsconfig.json                    # TypeScript 5.9 strict config
├── vite.config.ts                   # Vite 6 + Vitest jsdom config (port 1420)
├── .github/workflows/
│   ├── ci.yml                       # Rust core + Frontend + macOS/Windows Tauri check workflow
│   ├── pages.yml                    # Deploys ./website to GitHub Pages
│   └── release.yml                  # Tagged v* release builder for macOS (arm64/x64) & Windows via tauri-action
├── crates/diurn-core/               # Pure Rust domain core (platform-independent)
│   ├── Cargo.toml                   # Features: sqlite-bundled (default), sqlcipher (optional)
│   ├── src/
│   │   ├── lib.rs                   # Crate exports
│   │   ├── models.rs                # Core structs (Account, Calendar, Event, TaskItem, SecretString, etc.)
│   │   ├── db/mod.rs                # SQLite/SQLCipher WAL + FTS5 + 11 tables (SCHEMA_V1)
│   │   ├── time/mod.rs              # jiff TZDB + rrule RFC 5545 expansion, DST, split, Propose Times
│   │   ├── nlp/mod.rs               # 100% offline deterministic NLP (US/UK/IN English, 1,271 lines)
│   │   ├── sync/mod.rs              # CalendarProvider trait, Google/Graph/CalDAV/ICS adapters, 3-way merge, Busy Mirroring
│   │   ├── migration.rs             # ICS/CSV dry-run preview, dedupe, commit, batch Undo, RFC 5545 export
│   │   ├── guardrails.rs            # Daily call caps, deep-work floor, Friday cutoff, slot shielding
│   │   ├── travel.rs                # Offline flight/hotel/train/restaurant confirmation text parser
│   │   ├── ai/mod.rs                # Optional BYO-AI HTTP client (disabled by default)
│   │   ├── tasks/mod.rs             # TaskProvider trait, TodoistAdapter (deprecated v2 URL), time_block_task
│   │   ├── video.rs                 # 50+ video conference link detector + Zoom/Teams deep links
│   │   └── weather.rs               # Free Open-Meteo 7-day forecast client
│   └── tests/
│       ├── golden_nlp.rs            # 520-phrase golden NLP benchmark & span-dismissal test
│       ├── recurrence_props.rs      # DST, EXDATE, override, split, floating/all-day & proptest suite
│       ├── sync_harness.rs          # Fault-injected 2-device sync, 410/429, Graph loop & mirroring tests
│       ├── perf_100k.rs             # 100,000-event 10-year SQLite range & FTS5 search benchmark
│       ├── qa_edge_cases.rs         # Leap year, non-integer TZ offsets, FTS5 SQLi/Unicode, conflict lifecycle
│       └── migration_guardrails_travel.rs  # Migration, Guardrails & Travel Parser integration tests
├── src-tauri/                       # Tauri 2 desktop shell (NEVER compiled on macOS/Windows yet)
│   ├── Cargo.toml                   # Tauri 2 + tray-icon + keyring + notification/opener/global-shortcut
│   ├── build.rs                     # tauri_build::build()
│   ├── tauri.conf.json              # App ID app.diurn.calendar, CSP, macOS 13+, NSIS/MSI (MISSING icons/)
│   └── src/
│       ├── main.rs                  # Windows subsystem entry calling diurn_desktop_lib::run()
│       ├── lib.rs                   # 25 #[tauri::command] handlers, DB init, tray builder
│       └── keychain.rs              # OS Keychain / Credential Manager wrapper via keyring crate
├── src/                             # React 19 + TypeScript desktop UI
│   ├── main.tsx                     # React root mount
│   ├── App.tsx                      # Main calendar shell (CURRENTLY HARDCODED DEMO STATE; 1,786 lines)
│   ├── components/
│   │   ├── OnboardingWizard.tsx     # 3-step onboarding modal
│   │   ├── SettingsModal.tsx        # 5-tab Settings modal (Accounts, Mirroring, Guardrails, Optional AI, Vibe)
│   │   ├── ImportSwitchModal.tsx    # Drag-drop ICS/CSV import, shortcut presets & backup export modal
│   │   ├── TrialLicenseModal.tsx    # 15-day email trial + Polar.sh $20/$10 checkout & license modal (stub validation)
│   │   ├── ConflictModal.tsx        # Side-by-side 2-device conflict resolution modal
│   │   └── ShortcutsModal.tsx       # `?` keyboard shortcut cheat sheet
│   ├── lib/
│   │   ├── ipc.ts                   # Tauri invoke wrapper + JS fallback parseNlpLocal()
│   │   ├── migration.ts             # JS mirror of ICS/CSV import, guardrails & travel parser for browser preview
│   │   ├── shortcuts.ts             # macOS (⌘) vs Windows (Ctrl) shortcut label formatter
│   │   └── types.ts                 # Strict TypeScript interfaces
│   ├── styles/tokens.css            # Design tokens, Midnight Neon & Daybreak Pop themes, 4 Vibes, WCAG palettes
│   └── __tests__/
│       ├── setup.ts                 # @testing-library/jest-dom setup
│       └── app.test.tsx             # 11 Vitest UI & workflow tests
├── website/                         # Static marketing & download site (vanilla HTML/CSS/JS — zero build step)
│   ├── index.html                   # Single-page SuperCmd-hierarchy landing page + trial/Polar modals
│   ├── styles.css                   # Aurora animations, scroll reveals, spotlight cards, light/dark themes
│   ├── app.js                       # Scroll choreography, live quick-add simulator, trial/checkout modals
│   └── assets/                      # 4 custom AI-generated 3D JPEG illustrations (~37–49 KB each)
│       ├── everyday-life.jpg
│       ├── privacy-mirror.jpg
│       ├── travel-itinerary.jpg
│       └── calm-focus.jpg
├── prompts/
│   └── nl_fallback_v1.toml          # Versioned v1.0.0 optional BYO-AI JSON extraction prompt
├── prototype/
│   └── index.html                   # Superseded Phase 3 clickable HTML mockup (943 lines)
└── docs/
    ├── RESEARCH.md                  # Phase 0 competitor, pain-mining, OSS & API audit
    ├── PRD.md                       # Phase 1 personas, journeys, MoSCoW scope, risks
    ├── UX.md                        # Phase 2 IA, flows, screen states, shortcuts, a11y
    ├── DESIGN_SYSTEM.md             # Phase 3 tokens, density, heuristics critique
    ├── ARCHITECTURE.md              # Phase 4 stack, schema, sync, time, NLP, security, perf
    ├── BUILD_PLAN.md                # Phase 5 milestones
    ├── DECISIONS.md                 # Running decision table (D-001..D-016)
    ├── adr/ADR-001..005.md          # 5 Architecture Decision Records
    └── handover/                    # THIS handover dossier
```

### 3. Tech Stack & Exact Verified Versions

| Layer | Technology | Verified Version |
| :--- | :--- | :--- |
| **Rust Toolchain** | `rustc` / `cargo` (Edition 2021) | `1.100.0` |
| **Core Storage** | `rusqlite` (`libsqlite3-sys`, bundled SQLite WAL + FTS5; optional `sqlcipher`) | `0.32.1` (`libsqlite3-sys 0.30.1`) |
| **Time & Recurrence** | `jiff` (bundled IANA TZDB) + `rrule` (RFC 5545) | `0.2.46` / `0.14.0` |
| **Networking / Async** | `reqwest` (`rustls-tls`) + `tokio` + `async-trait` | `0.12.28` / `1.54.2` / `0.1.92` |
| **Desktop Shell** | Tauri 2 (`tauri`, `tauri-build`, `keyring`, `opener`, `notification`, `global-shortcut`) | `2.x` (`@tauri-apps/api 2.13.0`, `keyring 3`) |
| **Frontend UI** | React + ReactDOM + TypeScript + Vite | React `19.3.1`, TS `5.9.3`, Vite `6.4.6` |
| **Frontend Tests** | Vitest + Testing Library + jsdom | Vitest `3.2.7`, RTL `16.3.3`, jsdom `26.1.0` |
| **Package Manager** | Node.js / pnpm | Node `v22.23.5`, pnpm `12.21.0` |
| **Marketing Website** | Vanilla HTML5 / CSS3 / ES6 JS (zero build step) | Static (`website/`) |

### 4. Exact Commands (All Run Live on 2026-12-16)

| Purpose | Exact Command | Live Result (2026-12-16) |
| :--- | :--- | :--- |
| **Install frontend deps** | `pnpm install` | Succeeded (already installed; `pnpm-lock.yaml` v12) |
| **Format check (Rust)** | `cargo fmt --all -- --check` | **PASS** (exit 0) |
| **Lint (Rust)** | `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** (exit 0, 0 warnings) |
| **Test Rust core (all non-perf)** | `cargo test --workspace --lib --test golden_nlp --test migration_guardrails_travel --test qa_edge_cases --test recurrence_props --test sync_harness` | **PASS (28/28)** (`golden_nlp`: 520/520 = 100%, avg `0.835 ms`) |
| **Test 100k perf (debug solo)** | `cargo test --workspace --test perf_100k -- --nocapture` | **PASS (1/1)** (`34.79 ms` range, `1.12 ms` FTS5) — **NOTE: FAILED (`67.12 ms`) when run concurrently with Vitest!** |
| **Test 100k perf (release)** | `cargo test --workspace --release --test perf_100k -- --nocapture` | **PASS (1/1)** (`13.91 ms` range, `0.45 ms` FTS5) |
| **Typecheck (TS)** | `pnpm typecheck` | **PASS** (0 errors) |
| **Unit/UI tests (React)** | `pnpm test` | **PASS (11/11)** |
| **Build frontend bundle** | `pnpm build` | **PASS** (`dist/assets/index-*.js`: `310.61 kB` / `94.42 kB` gzip) |
| **Run frontend dev server** | `pnpm dev` | Vite dev server on `http://localhost:1420` (`vite.config.ts`) |
| **Run website locally** | `python3 -m http.server 4175 --directory website` | **PASS** (static files served directly; zero build step) |
| **Check Tauri Rust shell** | `cd src-tauri && cargo check --all-targets` | **FAILED on Linux VM:** `Package glib-2.0 was not found` (`pkg-config`). **UNVERIFIED on macOS & Windows.** |
| **Package desktop app** | `pnpm tauri:build` (requires installing `@tauri-apps/cli` first & adding `src-tauri/icons/`) | **NOT RUN / UNVERIFIED** (`@tauri-apps/cli` missing from `package.json`; icons missing; no macOS/Windows runner in VM) |

### 5. Environment Variables & Config Files (Names Only — Zero Secrets)

| File / Env Var | Purpose |
| :--- | :--- |
| `src-tauri/tauri.conf.json` | Tauri app metadata (`app.diurn.calendar`, v0.1.0), window size (`1280×840`, min `960×640`), strict CSP, bundle targets (`dmg`, `app`, `nsis`, `msi`), macOS min `13.0`. |
| `Cargo.toml`, `crates/diurn-core/Cargo.toml`, `src-tauri/Cargo.toml` | Rust workspace, crate features (`sqlite-bundled`, `sqlcipher`), Tauri dependencies. |
| `package.json`, `pnpm-workspace.yaml`, `tsconfig.json`, `vite.config.ts` | Frontend build/test configuration. |
| `prompts/nl_fallback_v1.toml` | Versioned v1.0.0 optional BYO-AI JSON parsing system prompt (compiled into binary via `include_str!`). |
| `CARGO_TERM_COLOR` (in `.github/workflows/ci.yml`) | Colored Cargo CI logs. |
| `GITHUB_TOKEN` (in `.github/workflows/release.yml`) | GitHub Actions built-in secret to create draft GitHub Releases. |
| *(Missing — Needed for Launch)* `APPLE_SIGNING_IDENTITY`, `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | Needed in GitHub Actions Secrets for macOS Developer ID code signing & notarization (not yet configured). |
| *(Missing — Needed for Launch)* `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Needed if Tauri auto-updater is added. |
| *(Runtime OS Keychain service: `app.diurn.calendar`)* | Stores `db_master_key` and `account:<account_id>` locally in macOS Keychain / Windows Credential Manager (`src-tauri/src/keychain.rs`). |

### 6. External Accounts & Services Required

| Service / Account | Status | Owner | What Is Still Missing |
| :--- | :---: | :--- | :--- |
| **GitHub Repository (`jokarsv1/diurn`)** | **Not set up** | Founder (`jokarsv1`) | Repo does not exist yet on GitHub (VM token lacks `createRepository` permission); must create private (or public) repo, push `main`, enable GitHub Pages (if public or Pro plan). |
| **Apple Developer Program (\$99/yr)** | **Not set up** | Founder | Required for macOS Developer ID Application certificate, notarization, and hardened runtime (without it, macOS Gatekeeper blocks users with "damaged/unverified developer"). |
| **Windows Code Signing Certificate** | **Not set up** | Founder | Needed to avoid Windows SmartScreen "Unknown publisher" red warning on `.exe`/`.msi` (Azure Trusted Signing or OV/EV cert). |
| **Google Cloud Project & OAuth 2.0 Client** | **Not set up** | Founder | Required to register OAuth client for `calendar` scope, submit Google OAuth app verification (privacy policy, homepage, YouTube demo video — takes 2–6 weeks). *(Custom user Google key exists as fallback.)* |
| **Microsoft Entra ID (Azure) App Registration** | **Not set up** | Founder | Required for Outlook / Microsoft 365 Graph OAuth PKCE (`Calendars.ReadWrite`, `offline_access`). |
| **Polar.sh Account & Product** | **Not set up** | Founder | Create org, **Diurn Annual (\$20/yr)** product with **15-day free trial**, **License Keys** benefit (prefix `DIURN`, 3 activations), discount code **`FIRST100`** (50% off, max 100 uses), and real Checkout Link URL. |
| **Domain Registrar & DNS** | **Not set up** | Founder | Buy domain (e.g., `diurn.app` or chosen final name), point DNS to hosting (GitHub Pages / Cloudflare Pages / Vercel), set up support email (`support@<domain>`). |
| **Website Hosting** | **Configured (not live)** | Founder | `.github/workflows/pages.yml` deploys `./website` to GitHub Pages (note: private GitHub repos require GitHub Pro/Team for GitHub Pages; **Cloudflare Pages** is free even for private repos and recommended if repo goes private!). |
| **Analytics & Search Console** | **Not set up** | Founder / Partner | Zero analytics currently; add privacy-friendly web analytics (e.g., Plausible/Umami/Cloudflare Web Analytics) + Google Search Console after domain is live. |
| **Transactional / Support Email** | **Not set up** | Founder | Polar.sh sends checkout receipts & license keys automatically; founder still needs a support inbox (`support@<domain>`) and optional email trial tracking backend if enforcing 15-day trials server-side. |

---

## C. Product: Feature Inventory

> Full detailed table with manual test steps & limits lives in [`FEATURES.md`](./FEATURES.md) (and is included verbatim in `HANDOVER_FULL.md`).

### Quick Rollup by Status
- **Verified in Rust Core, Unwired in Desktop UI (Partial):** SQLite WAL + FTS5 search, IANA TZ + RFC 5545 recurrence/DST/EXDATE/splits, 520-phrase offline NLP, Google/Graph/CalDAV/ICS HTTP adapters, 3-way merge & conflict parking, Busy Mirroring, ICS/CSV import + Undo + export, Focus Guardrails, Offline Travel Parser, Video link detection, Open-Meteo weather, BYO-AI HTTP client.
- **UI Interactive Demo Only (Hardcoded / Stub):** Views (`Dec 14–20, 2026` fixed week), OAuth account connection buttons, 15-day email trial (`localStorage` only, no expiry gate), Polar.sh checkout/license activation (`key.length >= 8` local check), Menu-bar `2m` countdown, `Mod+Shift+J` Join Call, PST-only Command Palette converter, Settings persistence.
- **Not Started:** Apple EventKit (macOS native calendar/Reminders), Google Tasks / Apple Reminders / Linear / Jira / Notion live sync, OAuth PKCE flow & token refresh, Background sync loop, Notification alarm scheduler, Year view, Public booking links, Auto-update, Crash reporting, Widgets / Siri / Deep links, Localization (i18n).

---

## D. Architecture

### 1. Module & Data-Flow Diagram

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│  React 19 + TypeScript UI (`src/`)                                           │
│  App.tsx · OnboardingWizard · SettingsModal · ImportSwitchModal              │
│  TrialLicenseModal · ConflictModal · ShortcutsModal                          │
│                                                                              │
│  [CURRENT GAP]: App.tsx renders hardcoded demo state + JS mirrors            │
│  (`src/lib/ipc.ts`, `src/lib/migration.ts`) instead of hydrating via IPC!    │
└───────────────────────────────┬──────────────────────────────────────────────┘
                                │ Tauri 2 IPC (`@tauri-apps/api/core`)
                                ▼ (25 #[tauri::command] handlers defined; only 3 fire-and-forget today)
┌──────────────────────────────────────────────────────────────────────────────┐
│  Tauri 2 Desktop Shell (`src-tauri/src/`)                                    │
│  lib.rs (AppState<Mutex<CalendarStore>>, TrayIconBuilder, IPC commands)      │
│  keychain.rs (OS Keychain / Windows Credential Manager via `keyring`)        │
│  [MISSING]: OAuth PKCE loopback server, background sync loop, alarm timer    │
└───────────────────────────────┬──────────────────────────────────────────────┘
                                │ Direct Rust library calls
                                ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│  Pure Rust Core (`crates/diurn-core/src/`)                                   │
│  ┌──────────────┐ ┌──────────────┐ ┌─────────────────┐ ┌──────────────────┐  │
│  │ db/mod.rs    │ │ time/mod.rs  │ │ nlp/mod.rs      │ │ guardrails.rs    │  │
│  │ SQLite WAL   │ │ jiff TZDB    │ │ 100% offline    │ │ travel.rs        │  │
│  │ FTS5 search  │ │ rrule 5545   │ │ deterministic   │ │ migration.rs     │  │
│  │ (opt cipher) │ │ DST/splits   │ │ (520/520 pass)  │ │ video.rs         │  │
│  └──────┬───────┘ └──────────────┘ └─────────────────┘ └──────────────────┘  │
│         │                                                                    │
│  ┌──────▼──────────────────────────────────────────────────────────────────┐ │
│  │ sync/mod.rs (SyncEngine, outbox, 3-way merge, Busy Mirroring)           │ │
│  │ ├─ GoogleCalendarAdapter  ──► https://www.googleapis.com/calendar/v3    │ │
│  │ ├─ MicrosoftGraphAdapter  ──► https://graph.microsoft.com/v1.0          │ │
│  │ ├─ CalDavAdapter (+ICS)   ──► https://caldav.icloud.com / CalDAV / ICS  │ │
│  │ └─ [EventKit NOT STARTED]                                               │ │
│  └─────────────────────────────────────────────────────────────────────────┘ │
│  ┌────────────────────────┐  ┌─────────────────────┐  ┌───────────────────┐  │
│  │ tasks/mod.rs (Todoist) │  │ weather.rs          │  │ ai/mod.rs (BYO)   │  │
│  │ [deprecated v2 URL]    │  │ Open-Meteo (free)   │  │ Disabled default  │  │
│  └────────────────────────┘  └─────────────────────┘  └───────────────────┘  │
└──────────────────────────────────────────────────────────────────────────────┘
```

### 2. Data Model (`crates/diurn-core/src/db/mod.rs:868-1047` & `models.rs`)
SQLite database at `<OS app_data_dir>/diurn.sqlite3` with `WAL` mode, `foreign_keys = ON`, and **11 tables + 1 FTS5 virtual table**:
- `accounts` (`id`, `provider`, `email`, `display_name`, `server_url`, `custom_oauth_client_id`, `status`, `last_sync_at`, timestamps)
- `calendars` (`id`, `account_id -> accounts`, `remote_id`, `name`, `color_token`, `hex_color`, `timezone`, `is_primary`, `is_read_only`, `is_visible`, `ctag`, `sync_token`, `sort_order`)
- `events` (`id`, `calendar_id -> calendars`, `remote_id`, `ical_uid`, `etag`, `title`, `description`, `location`, `video_url`, `video_provider`, `start_ts`, `end_ts`, `start_epoch_ms`, `end_epoch_ms`, `timezone`, `is_all_day`, `rrule`, `exdates_json`, `rdates_json`, `recurrence_master_id`, `recurrence_original_start`, `status`, `transparency`, `visibility`, `is_mirrored_shadow`, `mirror_source_event_id`, `custom_color`, `emoji_badge`, `attendees_json`, `alarms_json`, `raw_provider_json`, `local_version`, `deleted_at`, `updated_at`) — indexed on `(start_epoch_ms, end_epoch_ms)`, `(calendar_id, start_epoch_ms, end_epoch_ms)`, recurring partial index, `(calendar_id, remote_id)`, `(calendar_id, ical_uid)`, and `mirror_source_event_id`.
- `events_fts` (FTS5 virtual table synced via SQLite `AFTER INSERT/UPDATE/DELETE` triggers on `title`, `description`, `location`)
- `event_notes` (`event_id` PK, `series_uid`, `markdown`, `linked_urls_json`, `updated_at`)
- `tasks` (`id`, `source`, `remote_id`, `list_name`, `title`, `notes`, `due_ts`, `estimated_minutes`, `priority`, `status`, `scheduled_event_id`, `updated_at`)
- `calendar_sets` & `calendar_set_members` (many-to-many join)
- `mirror_rules` (`id`, `source_calendar_id`, `target_calendar_id`, `visibility_mode`, `custom_label`, `horizon_days`, `enabled`, `last_run_at`)
- `sync_outbox` (`id`, `account_id`, `calendar_id`, `entity_type`, `entity_id`, `op`, `idempotency_key`, `payload_json`, `base_etag`, `attempts`, `next_retry_at`, `last_error`, `created_at`)
- `sync_conflicts` (`id`, `event_id`, `local_snapshot_json`, `remote_snapshot_json`, `conflicting_fields_json`, `resolved_at`, `resolution`)
- `preferences` (`key` PK, `value_json`, `updated_at`)

### 3. Concurrency & Background Work
- **Today:** `src-tauri/src/lib.rs:23-25` wraps `CalendarStore` (`rusqlite::Connection`, which is `!Sync`) in a single `std::sync::Mutex<CalendarStore>` managed by Tauri. All 25 commands are synchronous Tauri commands locking that mutex.
- **Missing:** **No background async tasks exist yet** — no periodic sync scheduler (`tokio::spawn` loop), no OS wake/network-reconnect listener, no alarm notification scheduler, and no Polar license re-validation check. Note: When wiring `SyncEngine::sync_calendar` (which is `async` and makes network I/O), **do NOT hold the `Mutex<CalendarStore>` across `.await` points** — read outbox/state, drop lock, do HTTP, re-acquire lock to commit!

### 4. Performance (Measured vs Unverified)

| Metric | Target Budget | Measured Value | Status |
| :--- | :--- | :--- | :---: |
| **7-day range query on 100k events (10 yrs)** | `< 50 ms` | **`13.91 ms`** (release) / `34.79 ms` (debug solo) / `67.12 ms` (debug contested) | **VERIFIED** (release passes with 3.6× headroom) |
| **FTS5 full-text search on 100k events** | `< 16–50 ms` | **`0.45 ms`** (release) / `1.12 ms` (debug solo) | **VERIFIED** |
| **Offline NLP parse (520-phrase avg)** | `< 5 ms` | **`0.49–0.84 ms/phrase`** (debug) | **VERIFIED** |
| **Frontend JS bundle size** | Lean | `310.61 kB` (`94.42 kB` gzip) + CSS `24.13 kB` (`5.38 kB` gzip) | **VERIFIED** |
| **Desktop cold start time (macOS/Windows)** | `< 1 s` | **UNVERIFIED** (desktop binary never compiled/launched on macOS/Windows) | **UNVERIFIED** |
| **Idle RAM usage (RSS)** | `< 150 MB` | **UNVERIFIED** | **UNVERIFIED** |
| **60/120 fps scroll smoothness with 100k events in UI** | `60/120 fps` | **UNVERIFIED** (UI only renders 7 demo events today) | **UNVERIFIED** |

### 5. Security & Privacy
- **What leaves the device today:** **Nothing** in default offline/demo state (zero analytics, zero telemetry, BYO-AI disabled by default). Once live integrations are wired: direct HTTPS calls to Google/Microsoft/iCloud/CalDAV, optional Open-Meteo coordinates, optional user-configured AI provider, and Polar.sh license validation (`https://api.polar.sh`).
- **Token storage:** `src-tauri/src/keychain.rs` uses the `keyring` crate (macOS Keychain / Windows Credential Manager) under service `app.diurn.calendar`; `SecretString` (`crates/diurn-core/src/models.rs:6-28`) redacts `Debug`/`Display` as `[REDACTED]`.
- **Two security gaps to fix before launch (`BUG-05`):**
  1. Enable the `sqlcipher` feature in `src-tauri/Cargo.toml` so `diurn.sqlite3` is actually encrypted at rest (currently plaintext SQLite!).
  2. Replace `Uuid::now_v7()` key generation in `src-tauri/src/keychain.rs:39` with 32 bytes from `getrandom` / `OsRng`.
- **OS Permissions requested today:** None yet (`macOS.entitlements: null` in `tauri.conf.json`). Before launch: add hardened runtime entitlements, `NSCalendarsUsageDescription` (if EventKit added), network client entitlement, and notification permission flow.

---

## E. Decisions

See [`DECISIONS.md`](./DECISIONS.md) for the full 16-row decision log (`D-001` through `D-016`) including alternatives, trade-offs, and revisit recommendations.

---

## F. History

See [`HISTORY.md`](./HISTORY.md) for the complete dated build timeline, pivots, rejected/abandoned experiments, cut features, and unbuilt product wishlist.

---

## G. Bugs, Quality & Technical Debt

See [`BUGS.md`](./BUGS.md) (15 concrete bugs with severity, repro steps, files, and suspected causes; edge-case risks; full live test results; dead code & duplication) and [`TODO_SCAN.md`](./TODO_SCAN.md).

---

## H. Website (`website/`)

- **Stack & Hosting:** Static vanilla HTML5 (`website/index.html`, 705 lines), CSS3 (`website/styles.css`, 425 lines), ES6 JS (`website/app.js`, 267 lines), and 4 optimized JPEG illustrations (`website/assets/*.jpg`, 180 KB total). Zero build step, zero JS frameworks, Google Fonts (`Plus Jakarta Sans` + `Space Grotesk`).
- **Deploy Process:** `.github/workflows/pages.yml` uploads `./website` to GitHub Pages on every push to `main` touching `website/**`. **Caveat:** If the founder makes the GitHub repo **private**, GitHub Free does NOT support GitHub Pages on private repos — switch website deployment to **Cloudflare Pages** (free on private repos, instant previews, custom domain SSL) or keep `website/` in a separate public repo.
- **Domain & DNS Status:** **Not purchased / not configured** (`NONE`).
- **Pages Inventory (Single-Page Site):**
  - `/` (`website/index.html`) — Full consumer landing page (SuperCmd information hierarchy: Sticky Navbar → Hero + First 100 50% Off pill + Dual CTAs + Live Interactive Week Demo → 3× Lighter Speed Band → 4 Illustrated "In Practice" Cards → Plug & Play Providers → 16-Item Inventory Grid → Side-by-Side Competitor Table → "Four Pricey Apps (\$382/yr) → One \$20/yr Calendar" Savings Table → 01/02/03 Pillars → Numbered FAQ 01–06 → Final CTA → Trial & Polar Checkout Modals).
  - `<title>`: `Diurn — One Calm, Fast Calendar for Mac & Windows ($20/yr)`
  - `<meta name="description">`: `One calm, fast, private calendar for Mac & Windows. Start a 15-day free trial with your email, then $20/year — 50% off ($10/yr) for our first 100 users.`
- **SEO Status (MAJOR WORK NEEDED BY INCOMING PARTNER):**
  - `sitemap.xml`: **Missing**
  - `robots.txt`: **Missing**
  - Canonical `<link rel="canonical">`: **Missing**
  - Open Graph (`og:title`, `og:description`, `og:image`, `og:url`, `og:type`): **Missing** (also needs a `1200×630` social share image!)
  - Twitter/X Card tags (`twitter:card`, `twitter:title`, `twitter:image`): **Missing**
  - Structured Data (JSON-LD `SoftwareApplication` / `Offer` / `FAQPage`): **Missing**
  - Page Speed / Lighthouse score: **UNVERIFIED** (likely high given static HTML + 180 KB images, except render-blocking Google Fonts stylesheet)
  - Google Search Console: **Not registered** (no domain yet)
  - Dedicated legal & comparison pages (`/privacy`, `/terms`, `/refunds`, `/vs/fantastical`, `/vs/notion-calendar`): **Missing**
- **Download & Buy Flow Today:**
  - **`Buy now · $10/yr`** opens `#buyModal` (`website/index.html:660-701`) showing `\$20.00/yr → -\$10.00 (FIRST100) → \$10/year` with optional email prefill, linking to **`https://polar.sh/checkout/?discount_code=FIRST100`** (placeholder — **payments do NOT work yet** until founder creates Polar product & replaces URL!).
  - **`15-day free trial`** opens `#trialModal` (`website/index.html:621-656`) accepting an email address client-side only (**does NOT submit to any backend or database** — emails typed here are lost on reload!), then reveals `Download for Mac` & `Download for Windows` links pointing to **`https://github.com/jokarsv1/diurn/releases`** (not live yet).
- **Analytics, Forms & Email Capture:** **None wired.** No analytics script, no backend form endpoint for trial emails.
- **Copy & Brand Assets:**
  - Copy tone: Warm, everyday non-tech consumer language (zero acronyms).
  - Logo mark: Inline SVG gradient rounded-square `"D"` (`#6366f1 → #ec4899`) in `website/index.html:8,27` and CSS `.logo-mark` / `.brand-mark`.
  - Colors: Midnight dark default (`#06070f`, `#0c0e1d`) + Light mode (`#faf8ff`), accent gradient `#6366f1 → #a855f7 → #ec4899`, Mint `#34d399`, Amber `#fbbf24`, Pink `#f472b6`.
  - Fonts: `Space Grotesk` (display) + `Plus Jakarta Sans` (body).
  - Illustrations: `website/assets/{everyday-life,privacy-mirror,travel-itinerary,calm-focus}.jpg` (960×540 JPEGs, 37–49 KB each). No real macOS/Windows app screenshots or demo videos exist yet (only live interactive HTML widget).

---

## I. Launch Readiness Checklist

| Item | Status | Notes |
| :--- | :---: | :--- |
| **Code signing with Apple Developer ID** | **Not done** | No Apple Developer account, certificate, or CI signing secrets configured. |
| **macOS Notarisation** | **Not done** | `macOS.entitlements` is `null`; no notarization env vars in `release.yml`. |
| **DMG (macOS) & EXE/MSI (Windows) installer** | **Not done** | Configured in `tauri.conf.json` & `release.yml`, but never built; `src-tauri/icons/` and `@tauri-apps/cli` are missing. |
| **Auto-update (Tauri updater / Sparkle)** | **Not done** | Neither `tauri-plugin-updater` nor signing pubkey is added. |
| **Homebrew cask (and Winget)** | **Not done** | No tap/cask formula created (removed from consumer hero copy; optional power-user distribution later). |
| **Versioning & Changelog** | **Partial (Done for v0.1.0)** | `0.1.0` synced across `Cargo.toml`, `package.json`, `src-tauri/Cargo.toml`, `tauri.conf.json`; `CHANGELOG.md` exists (needs entry for Polar/$20 pricing pivot). |
| **Privacy Policy & Terms of Service** | **Not done** | Required for Google OAuth verification, Polar.sh compliance, and website footer. |
| **Refund Policy** | **Not done** | Required for Polar.sh checkout transparency (e.g., 14-day or 30-day no-questions-asked refund alongside 15-day free trial). |
| **Trial & Licence Enforcement** | **Not done** | UI modal exists (`TrialLicenseModal.tsx`), but uses placeholder Polar URL, `localStorage`-only trial, and accepts any 8+ char string without API validation. |
| **Support & Feedback Channel** | **Not done** | No support email (`support@<domain>`), Discord/GitHub Issues link, or in-app feedback button. |
| **Crash Reporting** | **Not done** | No local crash log export or opt-in crash reporter. |
| **Demo-Data Mode for Screenshots & Videos** | **Partial** | App currently *only* boots into attractive consumer demo data (`INITIAL_EVENTS`/`INITIAL_TASKS`), which is actually handy for marketing screenshots once real SQLite mode is separated behind a `--demo` flag! |

---

## J. Honest Self-Assessment

### 1. The 5 Weakest or Riskiest Parts of the App (and Why)
1. **The React UI and Rust Core are two separate islands (`BUG-01`).** This is the #1 engineering gap. The Rust backend (`diurn-core`) is genuinely strong, and the React UI looks great and passes 11 Vitest tests, **but they aren't actually talking to each other for real CRUD, date navigation, or persistence.** Everything the user currently sees in the UI is a hardcoded week (`Dec 14–20, 2026`).
2. **Zero live OAuth / sync / EventKit verification (`BUG-03`, `BUG-06`).** A calendar app lives or dies by sync reliability. Right now `GoogleCalendarAdapter`, `MicrosoftGraphAdapter`, and `CalDavAdapter` have only been exercised against unit/mock harnesses — never against real Google, Outlook, or iCloud accounts — and there is no OAuth PKCE browser sign-in, token refresh, or background sync loop yet. Plus CalDAV has real bugs (`list_calendars` stub, missing deletion tombstones, `TZID`-corrupting datetime parser, `remote_id` mismatch duplicate risk).
3. **`src-tauri` has never compiled on macOS or Windows (`BUG-02`).** Because everything was built on a headless Linux VM, we have zero verified proof that the Tauri 2 shell builds, renders fonts/CSP cleanly, shows the macOS Menu Bar / Windows System Tray icon, accesses macOS Keychain cleanly, or produces a `.dmg`/`.exe`.
4. **Trial & Polar.sh payments are completely un-enforced (`BUG-04`).** Placeholder checkout URL, no server/API verification of Polar license keys, `localStorage` trial with zero expiry gate, and unresolved conflict between MIT `LICENSE` and paid-only \$20/yr pricing.
5. **Unencrypted DB by default + missing schema migration runner (`BUG-05`).** The app markets "encrypted on your device", yet `sqlcipher` is disabled by default in `src-tauri/Cargo.toml` and `SCHEMA_V1` has no migration versioning (`PRAGMA user_version`), which will hurt as soon as v1.0.1 needs a column change.

### 2. Anything I Am NOT Confident Actually Works
- **Native macOS/Windows desktop compilation, Keychain prompts, and Tray icon rendering** (`UNVERIFIED` — never executed on macOS/Windows).
- **Live sync against Google Calendar, Microsoft Graph, and Apple iCloud CalDAV** (`UNVERIFIED` — especially recurring event exceptions, multi-calendar CalDAV discovery, and token expiry/refresh).
- **SQLCipher vendored OpenSSL compilation** (`--features sqlcipher` has never been compiled/tested).
- **BYO-AI live HTTP calls** (`crates/diurn-core/src/ai/mod.rs` — only tested in disabled mode).
- **Open-Meteo live weather & Todoist live API** (`TodoistAdapter` points to deprecated `/rest/v2`).
- **Real 100k-event scrolling FPS & `< 150 MB` idle RAM inside Tauri WebView** (`UNVERIFIED`).

### 3. Priority Fix Order Before Public Launch
1. **P0 — Compile & boot `src-tauri` natively on macOS (and Windows):** Add `@tauri-apps/cli`, generate `src-tauri/icons/`, fix `pnpm` v12 in CI, verify `.dmg`/`.exe` builds, fix tray `"quick_add"` & global shortcuts.
2. **P0 — Wire React UI to `diurn-core` SQLite via Tauri IPC + real date navigation:** Hydrate `bootstrap` & `query_occurrences`, replace hardcoded `Dec 14–20, 2026` with dynamic calendar navigation, wire full Event Edit/Create modal (start/end, all-day, recurrence, exceptions, attendees, alerts, notes), wire FTS5 search, preferences, migration, guardrails, and Rust NLP IPC.
3. **P0 — Build real OAuth 2.0 PKCE + token refresh + background sync loop + macOS EventKit:** Start with Google Calendar + macOS EventKit (covers huge % of Mac users cleanly without app-specific passwords!), then Outlook Graph & fixed CalDAV (`PROPFIND`, tombstones, `TZID` parsing, `412` conflict fetch, unified `remote_id`). Test rigorously on real accounts!
4. **P0 — Enable SQLCipher + `OsRng` DB key + `PRAGMA user_version` schema migrations.**
5. **P0 — Wire real Polar.sh Checkout & License Key Validation + 15-Day Trial:** Create Polar product (\$20/yr + 15-day trial + `FIRST100` 50% off), call Polar's `/v1/customer-portal/license-keys/activate` & `/validate` from Rust (cached securely with grace period for offline flights!), and decide how strictly to enforce the 15-day email trial (Polar's built-in 15-day trial checkout OR a tiny free Cloudflare Worker email-trial ledger).
6. **P1 — Signing, Notarization, Auto-Updater & Legal/SEO:** Apple Developer ID + notarization, Windows code signing, `tauri-plugin-updater`, Privacy/Terms/Refund pages, `sitemap.xml`/`robots.txt`/OG/JSON-LD, real app screenshots & 30-second demo video on the website.
7. **P1 — Fix remaining polish bugs:** Real DST-aware timezone gutter & Command Palette converter (via Rust `jiff`), real `Mod+Shift+J` opener, real Menu Bar next-meeting countdown, alarm notification scheduler, `Escape` closing `TrialLicenseModal`, and `--release` flag on `perf_100k` in CI.

### 4. Fantastical Power-User Comparison (Honest)
- **What a Fantastical user will notice is MISSING or WORSE today:**
  - No macOS EventKit (can't instantly mirror Apple Calendar / Apple Reminders yet).
  - No full event editor modal for recurring series exceptions (*"this event only"* / *"this and following"*), invitees/RSVP availability lookup, or travel time alerts.
  - No real macOS Menu Bar dropdown showing live next-meeting countdown directly in the macOS top bar + mini-month popover when main window is closed.
  - No Year view, no iOS/iPadOS/Apple Watch companion apps, no macOS Widgets or Siri Shortcuts, no public Scheduling/Openings booking URLs yet.
  - Calendar navigation & live provider sync aren't hooked up in UI yet.
- **What is BETTER than Fantastical (once P0 wiring lands):**
  - **65–82% cheaper:** \$20/yr (\$10/yr launch) vs Fantastical's ~\$57–\$90/yr, covering **both Mac and Windows** natively.
  - **Built-in Focus & Meeting Guardrails** (daily call caps, 2h deep-work floors, Friday cutoffs, shielded Propose Times) — Fantastical doesn't have this.
  - **100% Offline Travel & Booking Confirmation Parser** (paste flight/hotel/train/restaurant text → itinerary card with zero Gmail API permissions).
  - **Zero-Friction 60-Second Switch** with dry-run dedupe preview, Undo Import, and Fantastical/Google/Notion keyboard muscle-memory presets.
  - **100% Offline Indian/UK/US English NLP** (520/520 verified at `< 1 ms`) + optional BYO-AI (Ollama/Claude/OpenAI/Gemini) with zero forced cloud account.
  - **Private Busy Mirroring included** in the base \$20/yr price without requiring a higher tier or Flexibits cloud account.

---

## K. Open Questions & Backlog

### 1. Open Decisions Requiring Founder Sign-Off
1. **Private vs. Public Open-Source Repo:** Now that pricing is **paid-only (\$20/yr, \$10/yr launch, no free core)**, should the GitHub repo be **private** (like SuperCmd v2, protecting paid enforcement) or stay **public MIT** (relying on signed installer convenience)? If private, update `LICENSE`, `AGENTS.md`, `README.md`, and host `website/` on **Cloudflare Pages** (free for private repos) instead of GitHub Pages.
2. **Mac-First Launch vs. Simultaneous Mac + Windows Launch:** Launching macOS first (with native EventKit + polished DMG/notarization) cuts QA/signing surface in half for launch week, with Windows following 2–3 weeks later — OR ship both together. Confirm preference.
3. **Final Product Name & Domain:** Confirm **Diurn** (or pick another name from Phase 0 shortlist) and purchase the domain before submitting Google OAuth verification & Apple Developer ID.
4. **15-Day Trial Friction Preference:**
   - *Option A (Zero server, highest conversion):* Use Polar.sh's built-in **15-day free trial Checkout** (card upfront, \$0 charged for 15 days, auto-cancels/revokes key cleanly).
   - *Option B (No card upfront):* Keep email-only 15-day trial inside the app backed by a tiny free Cloudflare Worker KV store (`<email_hash> -> trial_start_ts`) so users can't reset trials by clearing app data.
5. **Google OAuth App Verification Timing:** Submitting Google Cloud OAuth verification (`calendar` scope) takes **2–6 weeks** and requires a live domain, privacy policy, and demo video — start this early in parallel with bug fixing!

### 2. Idea Backlog & Planned Features (Rough Solo-Engineer Effort)

| Feature | Rough Effort | Notes |
| :--- | :---: | :--- |
| Wire React UI to SQLite IPC + dynamic date navigation + full Event Editor | **5–7 days** | Highest priority (`BUG-01`). |
| OAuth 2.0 PKCE + token refresh + background sync loop (Google + Graph + CalDAV fixes) | **7–10 days** | Must test against live Google, M365, and iCloud accounts (`BUG-03`, `BUG-06`). |
| Native macOS EventKit Swift bridge (Calendars + Apple Reminders) | **3–5 days** | Huge UX win on macOS (zero app-specific passwords). |
| Polar.sh real product + Rust `/validate`/`/activate` + offline grace cache + trial gate | **2–3 days** | Unblocks revenue (`BUG-04`). |
| SQLCipher enablement + `OsRng` DB key + `PRAGMA user_version` migrations | **2 days** | Fixes `BUG-05`. |
| Desktop packaging, icons, Apple signing/notarization, Windows signing, auto-updater | **3–5 days** | Plus waiting time for Apple/Google reviews. |
| Website SEO (`sitemap.xml`, `robots.txt`, OG/Twitter, JSON-LD, `/vs/*`, legal pages) | **2–3 days** | Plus real screenshots & 30s screen recording. |
| Desktop notification alarm scheduler + real Menu Bar countdown + global shortcuts | **2–3 days** | Fixes `BUG-09`, `BUG-10`. |
| Public zero-server booking links (Cal.com integration OR 1-click user Cloudflare Worker) | **3–5 days** | Post-launch v1.1. |
| Deterministic Auto-Time-Blocking & dynamic task reflow | **4–6 days** | Post-launch v1.1. |
| Linear, Jira, Notion & Google Tasks adapters + updated Todoist API v1 | **4–6 days** | Post-launch v1.1. |
| Local loopback MCP server & Raycast/SuperCmd extension | **3–4 days** | Post-launch v1.1. |
| Smart travel buffers (Apple MapKit / BYO Maps) & `.eml`/PDF itinerary drop | **4–5 days** | Post-launch v1.2. |
| Year view + Linux builds (`.deb`/AppImage) | **3–4 days** | Post-launch v1.1. |
| iOS & Android companions + macOS Widgets / Siri / Apple Watch | **4–8 weeks** | Major v2.0 milestone. |

### 3. External Actions Still Needed (Founder)
- Purchase final domain & configure DNS + support email.
- Enroll in Apple Developer Program (\$99/yr) & optionally Windows Code Signing.
- Create Polar.sh organization, \$20/yr product (15-day trial + License Keys), and `FIRST100` (50% off, 100 max uses) discount.
- Create private (or public) GitHub repository (`jokarsv1/diurn`) and push local `main`.
- Create Google Cloud OAuth Client & Microsoft Entra App Registration (once domain + privacy policy are live).
- Record real 30-second product demo video & macOS/Windows screenshots once Tauri builds natively.

---

## L. Appendices

### L.1 Complete Dependency & License Audit (Verified 2026-12-16)

**Copyleft Audit Result:** **ZERO mandatory GPL/LGPL/AGPL/MPL copyleft dependencies** across all 206 resolved Rust workspace crates and all direct npm packages! *(The single transitive Rust crate mentioning LGPL is `r-efi 7.2.0`, triple-licensed `MIT OR Apache-2.0 OR LGPL-2.1-or-later`, legally used under MIT/Apache-2.0.)*

#### Direct Rust Dependencies (`crates/diurn-core/Cargo.toml` — Resolved in `Cargo.lock`)
| Crate | Resolved Version | License |
| :--- | :--- | :--- |
| `async-trait` | `0.1.92` | `MIT OR Apache-2.0` |
| `jiff` | `0.2.46` | `Unlicense OR MIT` |
| `regex` | `1.13.2` | `MIT OR Apache-2.0` |
| `reqwest` (`rustls-tls`) | `0.12.28` (`rustls 0.23.49`) | `MIT OR Apache-2.0` |
| `rrule` | `0.14.0` | `MIT OR Apache-2.0` |
| `rusqlite` (`bundled`) | `0.32.1` (`libsqlite3-sys 0.30.1`) | `MIT` |
| `serde` / `serde_json` | `1.0.230` / `1.0.157` | `MIT OR Apache-2.0` |
| `thiserror` | `2.0.21` | `MIT OR Apache-2.0` |
| `tokio` | `1.54.2` | `MIT` |
| `toml` | `0.8.23` | `MIT OR Apache-2.0` |
| `uuid` | `1.29.3` | `Apache-2.0 OR MIT` |
| `proptest` *(dev)* | `1.12.0` | `MIT OR Apache-2.0` |
| `tempfile` *(dev)* | `3.27.0` | `MIT OR Apache-2.0` |

#### Direct Rust Dependencies (`src-tauri/Cargo.toml` — Unresolved on Linux VM)
`tauri 2` (`MIT OR Apache-2.0`), `tauri-build 2` (`MIT OR Apache-2.0`), `tauri-plugin-global-shortcut 2` (`MIT OR Apache-2.0`), `tauri-plugin-notification 2` (`MIT OR Apache-2.0`), `tauri-plugin-opener 2` (`MIT OR Apache-2.0`), `keyring 3` (`MIT OR Apache-2.0`), `jiff 0.2`, `serde 1`, `serde_json 1`, `tokio 1`, `uuid 1`. *(Note: compiling `tauri` on Linux pulls system LGPL WebKitGTK dynamically; on macOS it uses Apple WKWebView and on Windows it uses Microsoft Edge WebView2.)*

#### Direct npm Dependencies (`package.json` — Verified in `node_modules/`)
| Package | Installed Version | License | Scope |
| :--- | :--- | :--- | :--- |
| `@tauri-apps/api` | `2.13.0` | `Apache-2.0 OR MIT` | runtime |
| `react` | `19.3.1` | `MIT` | runtime |
| `react-dom` | `19.3.1` | `MIT` | runtime |
| `@testing-library/jest-dom` | `6.9.1` | `MIT` | dev |
| `@testing-library/react` | `16.3.3` | `MIT` | dev |
| `@types/react` / `@types/react-dom` | `19.3.4` / `19.3.0` | `MIT` | dev |
| `@vitejs/plugin-react` | `4.7.0` | `MIT` | dev |
| `jsdom` | `26.1.0` | `MIT` | dev |
| `typescript` | `5.9.3` | `Apache-2.0` | dev |
| `vite` | `6.4.6` | `MIT` | dev |
| `vitest` | `3.2.7` | `MIT` | dev |

### L.2 Complete Git Log Summary (All Commits on `main`)

| Commit | Date (UTC) | Message | Files Touched |
| :--- | :--- | :--- | :--- |
| `e5d392f` | `2026-12-15 18:49:41` | `feat: Diurn v0.1.0 local-first calendar, Gen-Z UI, QA suites & GitHub Pages website` | 67 files (`docs/`, `crates/diurn-core/`, `src-tauri/`, `src/`, `website/`, `prototype/`, `.github/workflows/`, `prompts/`, configs) |
| `a03e044` | `2026-12-15 19:01:19` | `fix(qa): resolve all 8 visual QA polish catches in app and website` | 5 files (`src/App.tsx`, `src/styles/tokens.css`, `website/{index.html,styles.css,app.js}`) |
| `7b8cba2` | `2026-12-16 04:01:43` | `feat: zero-friction ICS/CSV switching, muscle-memory keymaps, Focus Guardrails & offline Travel Parser` | 17 files (`crates/diurn-core/src/{migration,guardrails,travel}.rs`, `tests/migration_guardrails_travel.rs`, `src-tauri/src/lib.rs`, `src/components/ImportSwitchModal.tsx`, `src/lib/migration.ts`, `src/App.tsx`, `SettingsModal.tsx`, `OnboardingWizard.tsx`, `website/index.html`, `CHANGELOG.md`, `docs/DECISIONS.md`) |
| `2a3e7ab` | `2026-12-16 04:03:41` | `docs: sync AGENTS.md repository layout` | 1 file (`AGENTS.md`) |
| `fb04c0e` | `2026-12-16 04:34:50` | `polish: remove developer jargon across app & website and set $5/yr Pro pricing` | 8 files (`src/App.tsx`, `ImportSwitchModal.tsx`, `OnboardingWizard.tsx`, `SettingsModal.tsx`, `app.test.tsx`, `website/{index.html,app.js}`, `docs/DECISIONS.md`) |
| `b0f20df` | `2026-12-16 07:00:54` | `feat: SuperCmd-inspired consumer website with bespoke art, 15-day email trial, and Polar.sh $5/yr (50% off FIRST100)` | 12 files (`src/components/TrialLicenseModal.tsx`, `src/App.tsx`, `OnboardingWizard.tsx`, `app.test.tsx`, `website/{index.html,styles.css,app.js}`, `website/assets/*.jpg`, `docs/DECISIONS.md`) |
| `b227974` | `2026-12-16 07:29:51` | `feat: update pricing to $20/yr ($10/yr for first 100 users)` | 7 files (`src/App.tsx`, `TrialLicenseModal.tsx`, `OnboardingWizard.tsx`, `ImportSwitchModal.tsx`, `website/{index.html,app.js}`, `docs/DECISIONS.md`) |

### L.3 Existing Visual Assets, Design Files & Specs
- **Website 3D illustrations (in repo):**
  - `website/assets/everyday-life.jpg` (960×540, 44.7 KB)
  - `website/assets/privacy-mirror.jpg` (960×540, 37.4 KB)
  - `website/assets/travel-itinerary.jpg` (960×540, 49.3 KB)
  - `website/assets/calm-focus.jpg` (960×540, 49.3 KB)
- **Clickable Phase 3 design prototype (in repo):** `prototype/index.html`
- **Design system & UX specs (in repo):** `docs/DESIGN_SYSTEM.md`, `docs/UX.md`, `src/styles/tokens.css`
- **No screen recordings or native macOS/Windows desktop screenshots exist yet** (earlier QA screenshot `final_step_35.png` lives only inside the ephemeral conversation artifact directory, not committed to repo).

### L.4 Prompts, Specs & Architecture Notes Used During Build
- `prompts/nl_fallback_v1.toml` — Versioned v1.0.0 optional BYO-AI JSON extraction system prompt.
- `AGENTS.md` — Founding principles, conventions & DoD.
- `docs/RESEARCH.md`, `docs/PRD.md`, `docs/UX.md`, `docs/DESIGN_SYSTEM.md`, `docs/ARCHITECTURE.md`, `docs/BUILD_PLAN.md`, `docs/DECISIONS.md`.
- `docs/adr/ADR-001-app-shell-tauri2.md` through `ADR-005-deterministic-nlp-and-byo-ai.md`.

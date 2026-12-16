# Diurn — Complete Handover Dossier (Single-File Bundle)

> **Generated:** 2026-12-16 · **Branch:** `main` · **Base Code Commit:** `b227974`  
> This single file combines `docs/handover/HANDOVER.md` and all five supporting files (`FEATURES.md`, `BUGS.md`, `DECISIONS.md`, `HISTORY.md`, `TODO_SCAN.md`) for easy sharing.

---

<!-- SOURCE: Master Handover (`docs/handover/HANDOVER.md`) -->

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

---

<!-- SOURCE: Supporting File 1: Feature Inventory (`docs/handover/FEATURES.md`) -->

# Feature Inventory (`docs/handover/FEATURES.md`)

> **Verification rule:** Statuses reflect what is verified end-to-end in the actual codebase as of commit `b227974` (2026-12-16). **Important architectural note:** `crates/diurn-core` implements real SQLite/FTS5 storage, recurrence, offline NLP, sync adapters, migration, guardrails, and travel parsing, and `src-tauri/src/lib.rs` exposes 25 Tauri IPC commands — **however, `src/App.tsx` currently renders hardcoded demo state (`INITIAL_EVENTS`, `INITIAL_TASKS`, `INITIAL_CALENDARS`) and only fires fire-and-forget `invokeTauri` calls (`bootstrap`, `create_from_nlp`, `run_busy_mirroring`) without hydrating UI state from SQLite.** Anything that only works in Rust tests or only in browser/React demo state is marked **Partial** or **Stub**, never **Done**.

| Feature | Status | Where in the code | How to test it manually | Known issues / limits |
| :--- | :---: | :--- | :--- | :--- |
| **Apple EventKit calendar sync (macOS)** | **Not started** | Enum variant only: `ProviderKind::Eventkit` in `crates/diurn-core/src/models.rs:38,50,61`. No Swift/Obj-C bridge exists. | Cannot test; no implementation exists. | Requires thin native Swift helper/plugin (`EventKit` framework) + `NSCalendarsUsageDescription` entitlement in `src-tauri/tauri.conf.json`. |
| **Google Calendar sync (REST v3)** | **Partial** | `GoogleCalendarAdapter` in `crates/diurn-core/src/sync/mod.rs:547-857`; `SyncEngine::sync_calendar` in `crates/diurn-core/src/sync/mod.rs:207-544`; mock tests in `crates/diurn-core/tests/sync_harness.rs`; UI toggle in `src/components/SettingsModal.tsx:140-178` & `OnboardingWizard.tsx:185-240`. | Rust mock suite: `cargo test --workspace --test sync_harness`. Live Google sync cannot be tested from UI yet. | **No OAuth 2.0 PKCE login flow, loopback callback server, or token refresh exists yet.** `AuthContext` requires a pre-fetched bearer token. `SyncEngine::sync_calendar` is never called by `src-tauri/src/lib.rs`. Live Google API calls are **UNVERIFIED**. OAuth scopes planned (`https://www.googleapis.com/auth/calendar`), not yet registered on Google Cloud. UI Connect button only toggles React boolean state. |
| **Microsoft 365 / Outlook sync (Graph v1.0)** | **Partial** | `MicrosoftGraphAdapter` in `crates/diurn-core/src/sync/mod.rs:859-1161` (uses `/v1.0`, `Prefer: IdType="ImmutableId"`, `calendarView/delta`, and `page_id_fingerprint` loop circuit breaker at `:191`); mock tests in `crates/diurn-core/tests/sync_harness.rs`. | Rust mock suite: `cargo test --workspace --test sync_harness`. Live M365 sync cannot be tested from UI yet. | **No Microsoft Entra OAuth PKCE flow or token refresh exists.** Not wired to `src-tauri` or background polling loop. Live Graph API calls are **UNVERIFIED**. Zero legacy EWS code (intentional). |
| **CalDAV / Apple iCloud sync** | **Partial** | `CalDavAdapter` in `crates/diurn-core/src/sync/mod.rs:1163-1441` (RFC 6578 `REPORT sync-collection`, `PUT` with `If-Match`/`If-None-Match`, `DELETE`, basic/bearer auth). | Rust unit/harness ICS roundtrip test in `crates/diurn-core/tests/sync_harness.rs`. Live iCloud CalDAV sync is **UNVERIFIED**. | 1) `list_calendars` (`sync/mod.rs:1250`) is a **stub** returning 1 hardcoded calendar (no `PROPFIND` principal/calendar-home-set discovery). 2) `pull_delta` (`sync/mod.rs:1358`) returns empty `deleted_remote_ids` (no 404 tombstone XML parsing). 3) `upsert_event` maps HTTP 412 to `SyncError::Provider` instead of `SyncError::Conflict`, bypassing 3-way merge. 4) `parse_ics_dt` (`:1470`) forces timed events to UTC `"Z"` regardless of `TZID`. |
| **ICS / Webcal read-only subscriptions** | **Partial** | `CalDavAdapter` with `ProviderKind::Ics` in `crates/diurn-core/src/sync/mod.rs:1282-1318` (`GET` + `If-None-Match` ETag + `304 Not Modified`). | No UI to add a Webcal URL yet; testable only via Rust unit test calling `CalDavAdapter::new(ProviderKind::Ics)`. | No UI input to subscribe to `webcal://` or `https://...ics` URLs; no periodic refresh loop; same `TZID` limitation in `parse_ics_dt`. |
| **Offline outbox, conflict resolution & write-back** | **Partial** | Rust core: `sync_outbox` + `sync_conflicts` tables in `crates/diurn-core/src/db/mod.rs:1015-1042`, `three_way_merge` + `backoff_seconds` in `crates/diurn-core/src/sync/mod.rs:123-187`, `resolve_conflict` in `db/mod.rs` & `src-tauri/src/lib.rs:269`. UI: `ConflictModal` in `src/components/ConflictModal.tsx` & `simulateConflict` in `src/App.tsx:417-455`. | Rust: `cargo test --workspace --test sync_harness` and `--test qa_edge_cases`. UI: Settings → Accounts → `Simulate Conflict` → choose Local or Remote; click top-bar `Synced` pill to toggle simulated offline mode. | Core 3-way field merge & outbox drain work in Rust mock tests, **but no background sync timer runs in Tauri yet**, and UI offline toggle / conflict resolver only mutates in-memory React state (does not call `resolve_conflict` IPC). |
| **Private Cross-Account Busy Mirroring** | **Partial** | Rust core: `SyncEngine::run_busy_mirroring` (`crates/diurn-core/src/sync/mod.rs`), `mirror_rules` table (`db/mod.rs:1004`), IPC `run_busy_mirroring` & `upsert_mirror_rule` (`src-tauri/src/lib.rs:236,281`). UI: Settings → Busy Mirroring (`src/components/SettingsModal.tsx`), shadow event rendering (`src/App.tsx:65`). | Rust: `cargo test --workspace --test sync_harness` (`private_busy_mirroring_*`). UI: Settings → `Busy Mirroring` → `Mirror Now`. | Ping-pong loop guard (`is_mirrored_shadow`, `X-DIURN-MIRROR:TRUE`) and orphan cleanup verified in Rust tests. In UI, clicking `Mirror Now` fires `invokeTauri('run_busy_mirroring').catch(() => {})` and updates label in React state only; no automatic wake/periodic runner exists yet. |
| **Views: Day, Week (3/5/7-day), Month, Agenda; mini-calendar; navigation** | **Partial** | `src/App.tsx` (View tabs `:555-568`, Week/Day/Month/Agenda renderers `:720-1120`, mini-month sidebar, `weekSpan` setting in `SettingsModal.tsx`). | Open app preview (`pnpm dev` or `dist/`), switch views via top tabs or keys `D`/`W`/`M`/`A`, toggle 3/5/7-day week in Settings → Vibe & Layout. | **Year view: Not started.** **Critical UI limitation:** `DAYS` (`src/App.tsx:33-41`) is hardcoded to `Mon Dec 14 – Sun Dec 20, 2026`; clicking `Today` (`T`) only shows a toast (`"Jumped to Today — Tue, Dec 15, 2026"`), and there is no real date-range pagination (prev/next week or month navigation) or clicking mini-calendar dates to load real dates from SQLite. |
| **Creating, editing & deleting events (all-day, recurring, exceptions, alerts, attendees, location, video, notes)** | **Partial** | Rust core: full CRUD in `crates/diurn-core/src/db/mod.rs`, RFC 5545 recurrence + EXDATE + override + `"this and following"` split in `crates/diurn-core/src/time/mod.rs`, IPC commands in `src-tauri/src/lib.rs:96-266`. UI: quick-add bar (`src/App.tsx:274-345`), right-rail Event Inspector (`src/App.tsx`), Delete + Undo toast (`:1712-1745`). | UI: create via top Magic Bar, click event to edit title/emoji/notes in Inspector, click `Delete Event` then `Undo`. Rust: `cargo test --workspace --test recurrence_props`. | **UI gaps:** No full event creation/edit modal for editing start/end dates, all-day toggle, recurrence rule editor, exception (`this only` / `this and following`) prompt, attendee invites/RSVP, or custom alert picker. UI edits only mutate React memory (never call `update_event`/`delete_event`/`upsert_event_note` IPC). |
| **Natural-language event entry (Offline NLP)** | **Partial** (Core **Done**, UI **Partial**) | Rust deterministic parser: `crates/diurn-core/src/nlp/mod.rs` (1,271 lines, zero AI, regex + `jiff`). Golden test suite: `crates/diurn-core/tests/golden_nlp.rs` (520 phrases). Browser/UI fallback parser: `parseNlpLocal` in `src/lib/ipc.ts:25-164`. | Rust: `cargo test --workspace --test golden_nlp -- --nocapture` (**520/520 = 100.00%**, ~0.5–0.8 ms/phrase). UI: type in top Magic Bar (e.g. `"Sync with Priya Thu 3pm-4pm on Zoom /Work remind 10m"`, `"Coffee tmrw half past 4"`), click token pills to dismiss false positives. | Rust engine supports US/UK/Indian English idioms (`tmrw`, `half past 4`, `DD/MM`), time ranges, durations, RRULE (`every other Tuesday until March`), alerts, locations, `/Calendar`, `todo:`, attendees, video hints, and false-positive dismissal. **Gaps:** 1) UI calls JS `parseNlpLocal` instead of Rust `parse_nlp_preview` IPC, so UI supports a smaller subset than Rust (e.g., no `DD/MM` dates, no `day after tomorrow`, no attendees). 2) Parser fails on deeply nested/ambiguous prose (`"meet after the board finishes unless Sarah is in London"`) — intended for optional BYO-AI fallback. |
| **Time zones, DST handling & secondary time-zone columns** | **Partial** | Rust core: `crates/diurn-core/src/time/mod.rs` using `jiff` (bundled IANA TZDB) + `rrule`; tests in `crates/diurn-core/tests/recurrence_props.rs` and `qa_edge_cases.rs` (IST +5:30, NPT +5:45, CHAST +12:45, DST gaps/folds, floating & all-day events). UI: dual gutter (`IST` + `PST`) in `src/App.tsx:91-94`, Command Palette converter in `src/App.tsx:529-539`. | Rust: `cargo test --workspace --test recurrence_props --test qa_edge_cases`. UI: inspect Week view left gutter (`IST`/`PST`); press `Cmd/Ctrl+K` and type `3pm PST to IST`. | **UI hardcoded:** Secondary TZ column is hardcoded to `IST` and `PST` (`istHour - 13.5`, ignoring DST!). Command Palette TZ converter regex (`src/App.tsx:529`) **only** matches `PST to IST`. No UI to customize pinned TZ columns or detect OS travel timezone changes. |
| **Calendar sets, colours, show/hide & filters** | **Partial** | Rust core: `calendar_sets` + `calendar_set_members` tables (`db/mod.rs:992-1002`), seeded defaults (`src-tauri/src/lib.rs:435-452`). UI: `INITIAL_SETS` (`All Calendars`, `Work Mode`, `Personal & Life`) and sidebar visibility toggles in `src/App.tsx:46-58,236-248`. | UI: click Calendar Set pills or press `Mod+Shift+1/2/3`; toggle calendar checkboxes in left sidebar. | Sets are hardcoded in React (`INITIAL_SETS`); no UI to create/edit/delete custom sets, change calendar colors, or auto-switch by Focus mode / geofence. |
| **Menu-bar / tray item, next-meeting countdown & 1-click Join Call** | **Partial** | Rust video link detector (50+ services + Zoom/Teams deep links): `crates/diurn-core/src/video.rs` + IPC `detect_video`. Tauri tray: `TrayIconBuilder` in `src-tauri/src/lib.rs:477-494`. UI popover & floating Join Call banner: `src/App.tsx` (`⏱ 2m` button, `menuBarOpen`, `joinBannerOpen`, `Mod+Shift+J`). | UI: click `⏱ 2m` top-bar button to open popover; click Join button on floating banner or press `Mod+Shift+J`. Native macOS/Windows tray: **UNVERIFIED** (not compiled on macOS/Windows yet). | 1) Tray `"quick_add"` menu item in `src-tauri/src/lib.rs:478,484-493` is a **no-op bug**. 2) Native tray does not yet display dynamic live countdown text in macOS menu bar title. 3) UI countdown `"2m"` is hardcoded static text (`src/App.tsx:627`) and `Mod+Shift+J` (`:483`) shows a hardcoded toast instead of launching a real URL via `tauri-plugin-opener`. |
| **Command palette & keyboard shortcuts** | **Partial** | UI: `src/App.tsx:467-550,1411-1511`, `src/components/ShortcutsModal.tsx`, `src/lib/shortcuts.ts`. Muscle-memory presets (`diurn`, `google_notion`, `fantastical_apple`) in `ImportSwitchModal.tsx` & `SettingsModal.tsx`. | UI: press `Mod+K` (palette), `?` (cheat sheet), `N`/`C` (Magic Bar), `D`/`W`/`M`/`A` (or `1`-`4` in Google/Notion preset), `T`, `P`, `Mod+,`, `Mod+Shift+1/2/3`, `Mod+Shift+J`, `Esc`. | **Global OS-wide hotkeys** (`Cmd/Ctrl+Shift+N`, `Cmd/Ctrl+Shift+J` when app is unfocused): **Not wired** (`tauri-plugin-global-shortcut` is in `src-tauri/Cargo.toml` but never initialized in `run()`). Palette TZ converter only handles `PST to IST`. Palette search filters in-memory React array, not Rust FTS5. |
| **Tasks & reminders integration** | **Partial** | Rust core: `tasks` table (`db/mod.rs:977`), `TodoistAdapter` + `time_block_task` (`crates/diurn-core/src/tasks/mod.rs`), IPC `schedule_task_block` & `upsert_task` (`src-tauri/src/lib.rs:215,287`). UI: right-rail Task list, quick-add, `+ Grid` 1-click time-block & drag-drop (`src/App.tsx`), Todoist CSV import (`src/components/ImportSwitchModal.tsx`). | UI: add a task in right rail, click `+ Grid` (or drag onto grid) to create a calendar block. | `TodoistAdapter` targets deprecated `https://api.todoist.com/rest/v2` and is not wired to Tauri IPC or UI. **Apple Reminders, Google Tasks, Linear, Jira, Notion adapters: Not started** (tasks in UI simply display static source badges `"Todoist"`, `"Apple Reminders"`, `"Google Tasks"`). |
| **Availability & booking links (Propose Times)** | **Partial** | Rust core: `format_proposed_slots` (`crates/diurn-core/src/time/mod.rs`), `check_slot_against_guardrails` (`crates/diurn-core/src/guardrails.rs`), IPC `propose_times_snippet` (`src-tauri/src/lib.rs:243`). UI: `Propose Times` mode (`P`) in `src/App.tsx:400-415`. | UI: press `P` or click `Propose Times`, click open hour slots on Week grid, click copy snippet. | Clipboard snippet works in UI (`IST` + hardcoded `PST`). **Public booking URLs** (Cal.com integration, static GitHub/Cloudflare Pages availability page, or 1-click Cloudflare Worker): **Not started** (deferred to v1.1 per PRD). |
| **Focus & Meeting Guardrails** | **Partial** | Rust core: `crates/diurn-core/src/guardrails.rs` + IPC `evaluate_day_guardrails` (`src-tauri/src/lib.rs:372`) + tests in `tests/migration_guardrails_travel.rs`. UI: Today's Energy card guardrail pill, Settings → Guardrails tab, Propose Times shielding (`src/App.tsx`, `src/lib/migration.ts`, `SettingsModal.tsx`). | Rust: `cargo test --workspace --test migration_guardrails_travel`. UI: click `🛡️ Guardrails OK` pill in sidebar to open Settings → Guardrails and adjust call cap / deep-work floor / Friday cutoff. | Works cleanly in Rust tests and React UI preview (for hardcoded today `dayOffset === 1`), but UI evaluates via JS `evaluateGuardrailsLocal` rather than Rust IPC and does not persist config to SQLite yet. |
| **Offline Travel & Booking Confirmation Parser** | **Partial** | Rust core: `crates/diurn-core/src/travel.rs` (flights, hotels, trains, restaurants; zero Gmail API) + IPC `parse_booking_confirmation` (`src-tauri/src/lib.rs:356`) + tests in `tests/migration_guardrails_travel.rs`. UI: integrated directly in Magic NLP Bar (`src/App.tsx:226-299`, `src/lib/migration.ts`). | UI: paste `"IndiGo Flight 6E 214 BLR -> DEL tomorrow 7:30am PNR: XK92PQ"` into top Magic Bar and press Enter. | Regex-based extraction covers common flight/hotel/train/restaurant formats. Does **not** yet parse `.eml` attachments, PDF boarding passes, or screenshots, nor fetch live flight status APIs. UI uses JS mirror (`parseBookingConfirmationLocal`) instead of Rust IPC. |
| **Zero-Friction Switch & Import (`.ics` / `.csv`) + Portable Export** | **Partial** | Rust core: `crates/diurn-core/src/migration.rs` (preview, UID+fingerprint dedupe, commit, batch Undo, RFC 5545 `.ics` export, CSV import) + 4 IPC commands (`src-tauri/src/lib.rs:311-353`). UI: `src/components/ImportSwitchModal.tsx`, `src/lib/migration.ts`. | UI: click `📥 Import` in sidebar or `Mod+K` → `Switch & Import` → drop `.ics`/`.csv` or click `Try Sample` → review preview → `Import` → test `Undo Import` or `Export .ics Backup`. | Works end-to-end in Rust tests AND in React UI preview, **but UI uses JS parser (`src/lib/migration.ts`) rather than calling the Rust `commit_ics_import`/`export_all_events_ics` IPC**, so imported items live in React memory only until bridged. |
| **AI provider layer (Optional BYO-AI)** | **Partial** | Rust core: `ByoAiClient` in `crates/diurn-core/src/ai/mod.rs` (Disabled default, Ollama, LM Studio, OpenAI-compatible, OpenAI, Anthropic, Gemini, OpenRouter) + versioned prompt `prompts/nl_fallback_v1.toml`. UI: Settings → `Optional AI` (`src/components/SettingsModal.tsx:43-51,318-394`). | Rust: `cargo test --workspace --lib` (verifies disabled zero-network guarantee & prompt TOML loading). UI: Settings → `Optional AI`. | **Not wired to Tauri IPC or NLP fallback pipeline.** Live HTTP calls to Ollama/OpenAI/Anthropic/Gemini/OpenRouter are **UNVERIFIED**. UI "Store Key" button sets boolean `apiKeySet: true` in React state and **discards the entered key** (does not call `save_account_secret` IPC). |
| **Search** | **Partial** | Rust core: SQLite FTS5 virtual table `events_fts` + triggers + punctuation sanitization (`crates/diurn-core/src/db/mod.rs:942-967`, `search_events`) + IPC `search_events` (`src-tauri/src/lib.rs:195`). UI: `Mod+K` Command Palette substring filter (`src/App.tsx:540-548`). | Rust: `cargo test --workspace --release --test perf_100k` (**0.45 ms** across 100k events) and `--test qa_edge_cases` (SQLi/punctuation/Unicode). UI: press `Mod+K` and type `"Dentist"`. | Rust FTS5 is verified and sub-millisecond, **but UI Command Palette only does client-side `.includes()` over the 7 demo events** instead of calling `search_events` IPC. |
| **Notifications** | **Stub** | `tauri-plugin-notification = "2"` in `src-tauri/Cargo.toml:23`, initialized in `src-tauri/src/lib.rs:460`. `alarms` JSON stored in `events` table (`db/mod.rs`). | Cannot trigger real OS notifications yet. | **No background alarm scheduler exists** to fire desktop notifications before events start, and no macOS/Windows notification permission prompt UI exists. |
| **Settings & preferences** | **Partial** | Rust core: `preferences` KV table (`db/mod.rs:1043`) + IPC `set_preference` / `get_preference` (`src-tauri/src/lib.rs:293-308`). UI: 5-tab modal (`Accounts`, `Busy Mirroring`, `Guardrails`, `Optional AI`, `Vibe & Layout`) in `src/components/SettingsModal.tsx`. | UI: click `⚙` or press `Mod+,`. | Settings work interactively in-session (theme, 4 accent vibes, density, 3/5/7d week span, guardrails, shortcuts), **but none of them persist to SQLite (`set_preference`) or `localStorage`** across reloads (only `diurn_onboarded_v1` and `diurn_trial_v1` use `localStorage`). |
| **Onboarding & OS permission prompts** | **Partial** | UI: 3-step `OnboardingWizard` (`src/components/OnboardingWizard.tsx`: Theme/Vibe → Calendars/Mirroring/Import → Magic Bar playground). | UI: Settings → Vibe & Layout → `Replay Onboarding`, or clear `localStorage['diurn_onboarded_v1']` and reload. | **OS permission prompts (macOS Calendar/EventKit access, Notifications, Accessibility): Not started.** Step 2 "Connect" buttons only toggle React demo booleans. |
| **Widgets, Shortcuts/Siri, deep links / URL scheme** | **Not started** | Planned in `docs/PRD.md` (v1.0 SHOULD / v2.0 MUST). No `diurn://` URL scheme registered in `src-tauri/tauri.conf.json`, no WidgetKit/AppIntents Swift extensions. | Cannot test. | Requires native Swift extensions for macOS/iOS widgets & Siri/App Intents, and `tauri-plugin-deep-link` for `diurn://`. |
| **Trial, licence keys & payments (Polar.sh)** | **Stub / Partial** | UI: `src/components/TrialLicenseModal.tsx` (`15-day email trial`, `FIRST100` 50% off -> `\$10/yr` vs `\$20/yr`, Polar checkout link + license key input); top-bar pill in `src/App.tsx:590-600`; website modals in `website/index.html:621-705` & `website/app.js:211-267`. Tested via Vitest (`app.test.tsx:185-203`). | UI: click `✨ 15-day trial · $10/yr` in top bar → enter email → click `Start Trial` → inspect Polar checkout URL → paste any ≥ 8-char string to test UI unlock. | **BLOCKER FOR LAUNCH:** 1) Polar Checkout URL is still the generic placeholder `https://polar.sh/checkout/` (no real Polar product/org/checkout link created yet). 2) License activation in `TrialLicenseModal.tsx:46-54` **only checks `key.length >= 8`** — it does NOT call Polar's `POST https://api.polar.sh/v1/customer-portal/license-keys/validate` or `/activate` API yet! 3) 15-day trial is stored in client `localStorage` (`diurn_trial_v1`), trivially resettable, and **never gates/locks app access when `daysLeft === 0`**. |
| **Auto-update, crash reporting & analytics** | **Not started** | Mentioned in `docs/ARCHITECTURE.md` (Tauri updater / Sparkle). Not added to `src-tauri/Cargo.toml` or `tauri.conf.json`. | Cannot test. | Zero telemetry/analytics (intentional privacy default, though website also has no analytics). No `tauri-plugin-updater`, no Sentry/crashpad, no signing pubkey configured. |
| **Data storage, encryption, backups & migrations** | **Partial** | Rust core: `crates/diurn-core/src/db/mod.rs` (SQLite WAL, 11 tables + FTS5 virtual table, `SCHEMA_V1`), `src-tauri/src/lib.rs:462-471` (`<app_data_dir>/diurn.sqlite3`), `src-tauri/src/keychain.rs` (`keyring` crate). Portable `.ics` backup export in `migration.rs`. | Rust: `cargo test --workspace`. | **CRITICAL CAVEATS:** 1) `sqlcipher` Cargo feature is **OFF by default** in `crates/diurn-core/Cargo.toml:9` and NOT enabled in `src-tauri/Cargo.toml:16` — so `diurn.sqlite3` is currently **UNENCRYPTED plaintext SQLite** unless built with `sqlcipher` feature! 2) `keychain::get_or_create_db_key()` uses two `Uuid::now_v7()` values (weak entropy/timestamp prefix instead of `OsRng`). 3) No versioned schema migration runner (`PRAGMA user_version` / migration table) exists yet — only `CREATE TABLE IF NOT EXISTS` in `SCHEMA_V1`. |
| **Accessibility & localisation** | **Partial** | ARIA landmarks (`banner`, `main`, `dialog`, `tablist`, `status`), `aria-label`, Okabe-Ito color-blind-safe palette & `prefers-reduced-motion` in `src/styles/tokens.css`, `website/styles.css`, and `src/App.tsx`. Tested in `src/__tests__/app.test.tsx:112-134`. | Run `pnpm test`, inspect keyboard navigation & reduced-motion media queries. | **Localisation (i18n): Not started** (English-only UI, though NLP understands US/UK/Indian English idioms & Unicode search). Full screen-reader audit (VoiceOver/NVDA) and automated axe-core WCAG 2.2 AA audit are **UNVERIFIED**. |
| **Weather overlay (Open-Meteo)** | **Partial** | Rust core: `fetch_open_meteo_7day` & `wmo_code_to_icon` in `crates/diurn-core/src/weather.rs`. UI: hardcoded weather icons in `DAYS` (`src/App.tsx:33-41`). | Live Open-Meteo fetch is **UNVERIFIED** (no Tauri IPC command exposes `weather.rs` yet). | UI day headers display hardcoded weather (`☀️ 27°`, `⛅ 26°`, etc.) rather than real Open-Meteo data. |

---

<!-- SOURCE: Supporting File 2: Known Bugs, Quality & Technical Debt (`docs/handover/BUGS.md`) -->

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

---

<!-- SOURCE: Supporting File 3: Decision Log (`docs/handover/DECISIONS.md`) -->

# Decision Log (`docs/handover/DECISIONS.md`)

> Consolidates all 16 recorded architectural, product, UX, and commercial decisions (`D-001` through `D-016` from `docs/DECISIONS.md` and `docs/adr/ADR-001..005`), expanded with alternatives considered, trade-offs, and revisit flags for the incoming partner.

| ID | Date / Phase | Decision | Alternatives Considered | Why Chosen | Trade-offs | Should Be Revisited? |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **D-001** | 2026-12-15 · Pre-Phase 0 | Strict gated workflow (`AGENTS.md`, `docs/DECISIONS.md`, no code before Phase 5 plan). | Jump straight into coding MVP. | Keeps founder principles (local-first, zero server, privacy) enforced across sessions. | Slower initial code start; later docs drifted slightly during rapid commercial pivots (`D-015`/`D-016`). | **Yes (quick cleanup):** Sync `AGENTS.md`, `README.md`, and `LICENSE` once open-vs-private repo decision is locked. |
| **D-002** | 2026-12-15 · Phase 0 | Anchored strategy on Dec 2026 competitor audit (`docs/RESEARCH.md`). | Rely on original kickoff assumptions. | Discovered Fantastical Windows exists (but lags), Morgen killed free tier (\$180+/yr), Amie pivoted to AI notes (\$240+/yr), Notion Calendar added Outlook but remains cloud-bound. | Validated strong price/privacy/offline wedge. | **No** (re-check competitor pricing before launch press). |
| **D-003** | 2026-12-15 · Phase 0 | Designed around May 2026 Google Calendar quota cap (10k req/min, 1M/day) and Microsoft Graph `calendarView/delta` infinite `$skiptoken` loop bug. | Standard naive polling / full-list fetches. | Prevents shared OAuth quota exhaustion and sync hangs on recurring M365 calendars. | Adds `page_id_fingerprint` cycle breaker and optional custom Google OAuth key complexity. | **No** (keep; verify against live Google & M365 accounts). |
| **D-004 / D-005** | 2026-12-15 · Phase 0–1 | Working product name: **Diurn** (shortlist: `Diurn`, `Daynotch`, `Kairic`, `Calstone`, `Quoin`). | Fantastical-like names (rejected per Original Identity rule). | Clean trademark/App Store preliminary screen; short, memorable, Latin root (*diurnus* = daily). | Domain and formal trademark registration have NOT been purchased yet. | **Yes (before launch):** Founder must lock final name and buy domain (`diurn.app` / `.com`). |
| **D-006** | 2026-12-15 · Phase 1 | Priority Top-3 calendar providers: (1) Google Calendar REST v3, (2) Microsoft 365 / Outlook via Graph v1.0 (zero legacy EWS), (3) Apple iCloud / CalDAV + read-only ICS. | Supporting only Google/iCloud, or building EWS. | Covers ~95% of desktop calendar users; Microsoft is retiring EWS. | Live OAuth + EventKit bridge remain unfinished (`BUG-03`). | **Yes (for Mac UX):** Prioritize native macOS EventKit bridge early so Mac users can connect Apple Calendar/iCloud without app-specific passwords. |
| **D-007** | 2026-12-15 · Phase 2–3 | Keyboard-first UX, Okabe-Ito color-blind-safe palettes, Comfortable/Compact density, WCAG 2.2 AA landmarks, clickable HTML prototype (`prototype/index.html`). | Generic unstyled scaffold or copying Fantastical layout. | Original identity + verified ergonomics before writing React UI. | `prototype/index.html` is now superseded by `src/` (can be archived). | **No** (run real VoiceOver/axe-core audit before v1.0). |
| **D-008** | 2026-12-15 · Phase 4 (`ADR-001`) | App shell: **Tauri 2** (Rust core + React 19 / TypeScript UI) targeting **macOS (13+ Apple Silicon & Intel)** and **Windows (10/11)** first. | Native Swift + Kotlin; Electron; Flutter. | Shared 100% Rust core + UI across macOS & Windows by a solo builder; avoids Electron's ~400–600 MB RAM overhead; thin native Swift helpers can be added later for EventKit/Widgets. | Tauri shell is still uncompiled on macOS/Windows; macOS-native widgets/Siri/EventKit still require Swift FFI/plugin work. | **Worth evaluating:** If the partner decides to launch **Mac-only first** (like SuperCmd v2), Tauri 2 still works great — OR a native SwiftUI shell wrapping `diurn-core` via UniFFI is an option if Mac-native polish matters more than day-one Windows. |
| **D-009** | 2026-12-15 · Phase 4 (`ADR-002..004`) | Storage/Time/Sync stack: **SQLite WAL + optional SQLCipher + FTS5** (`rusqlite`), **`jiff`** (bundled IANA TZDB) + **`rrule`** (RFC 5545), unified `CalendarProvider` trait + transactional outbox + 3-way field merge + private Busy Mirroring loop guard. Zero copyleft deps (rejected `ical.js` MPL-2.0). | Hand-rolled recurrence/TZ math; Postgres/cloud DB; `ical.js` (MPL-2.0). | Zero server cost, sub-ms FTS5 search (`0.45 ms` release on 100k events), rock-solid DST/recurrence, MIT/Apache-2.0 license purity. | `sqlcipher` feature still disabled by default (`BUG-05`); `SCHEMA_V1` lacks versioned migrations. | **No on stack choice**; **Yes on enabling SQLCipher & adding schema version migrations** immediately. |
| **D-010** | 2026-12-15 · Phase 4–5 (`ADR-005`) | 100% offline deterministic Rust NLP (`crates/diurn-core/src/nlp/mod.rs`) with US/UK/Indian English idioms + optional disabled-by-default BYO-AI fallback (`prompts/nl_fallback_v1.toml`). | Cloud LLM-only parsing; JS `chrono-node`. | Sub-ms (`~0.5–0.8 ms/phrase`), 100% offline, **520/520 (100%)** golden pass rate, zero API cost. | Complex multi-clause prose still requires optional AI; UI currently runs a smaller JS mirror (`parseNlpLocal`) instead of Rust IPC. | **No on Rust engine**; wire UI to Rust `parse_nlp_preview` IPC so UI gets full 520-phrase fidelity. |
| **D-011 / D-012** | 2026-12-15 · v0.1.0 & QA | Gen-Z neo-tactile UI (Midnight Neon + Daybreak Pop themes, 4 live Accent Vibes), 3-step onboarding wizard, QA edge-case test suites, static GitHub Pages marketing site (`website/`), GitHub Actions CI/Release/Pages workflows. | Plain minimalist system chrome; Next.js/Vercel website. | Visually memorable, zero website hosting cost, zero JS framework bloat on marketing site. | `website/` has zero SEO scaffolding (`sitemap.xml`, `robots.txt`, OG tags, JSON-LD) yet. | **Yes (SEO & polish):** Incoming partner will add full SEO & analytics to `website/`. |
| **D-013** | 2026-12-16 · Adoption | Built **Zero-Friction Switch** (`migration.rs` + `ImportSwitchModal` — `.ics`/`.csv` preview/dedupe/Undo + Google/Notion/Fantastical keyboard presets), **Focus Guardrails** (`guardrails.rs`), and **Offline Travel Parser** (`travel.rs`, zero Gmail API). | Gmail API email scanning (rejected due to annual paid CASA third-party security audit); standalone cluttered tabs. | Removes switching friction & adds high-impact differentiators without cluttering the main calendar grid or triggering Google restricted-scope audits. | Currently duplicated in `src/lib/migration.ts` for browser preview; needs wiring to Rust IPC. | **No on design**; wire UI directly to Rust IPC commands. |
| **D-014** | 2026-12-16 · Copy & Pricing v1 | Scrubbed developer jargon (`REST v3`, `syncToken`, `Graph delta`, `FTS5`, `SQLCipher`, `RFC`, `BYO-AI`) from all user-facing UI and website copy; tucked custom Google OAuth key under collapsed `Advanced`; briefly set pricing to Free Core + \$5/yr Pro. | Developer-centric marketing copy; \$49 one-time Pro. | Founder feedback: product is for everyday non-tech people, not developers. | Superseded immediately on pricing by `D-015` and `D-016`. | **No on plain-English copy** (keep all user copy jargon-free!). |
| **D-015** | 2026-12-16 · Commercial Pivot | **Dropped free core** (paid-only app with **15-day free trial linked to email ID**); adopted **Polar.sh** Checkout Links + built-in License Keys + `FIRST100` (50% off for first 100 users); redesigned `website/` to match `supercmd.sh`'s information hierarchy with 4 bespoke 3D lifestyle illustrations and richer scroll animations. | Free MIT core + paid Pro; Stripe direct (requires handling global VAT/GST manually); Lemon Squeezy / Paddle. | Founder explicitly chose paid-only + 15-day email trial + Polar.sh (recommended by a friend; zero license server needed; Merchant of Record handles global tax). | **Unresolved tension:** Repo still carries `LICENSE` (MIT) and open-source wording in `AGENTS.md`/`README.md`, which conflicts with paid-only enforcement unless repo is kept **private** (like SuperCmd v2). Trial & Polar validation are currently client-side stubs (`BUG-04`). | **Yes (HIGH PRIORITY):** Founder must decide private repo vs open-source; partner must implement real Polar.sh license validation + tamper-resistant email trial check. |
| **D-016** | 2026-12-16 · Final Pricing Lock | Updated pricing from \$5/yr (\$2.50 launch) to **\$20/year** regular price, with **first 100 users paying \$10/year** (50% off via `FIRST100`) after the 15-day free trial. | \$5/yr (\$2.50 launch); \$10/yr; \$49 one-time. | Founder decision; boosts Polar.sh net margin to ~91–93% (\$18.20–\$18.50 net on \$20/yr; \$8.85–\$9.00 net on \$10/yr) and drops break-even on Apple Developer (\$99) + domain (\$12) to ~13 launch users, while still 65% cheaper than Fantastical (\$57/yr). | Needs matching Polar.sh product (\$20/yr + 15-day trial) and `FIRST100` (50% off, max 100 redemptions) configured in Polar dashboard. | **No** (locked by founder; revisit only if conversion data warrants after launch). |

---

<!-- SOURCE: Supporting File 4: Build History (`docs/handover/HISTORY.md`) -->

# Build History & Product Evolution (`docs/handover/HISTORY.md`)

> Chronological record of how Diurn evolved from initial brief to commit `b227974` (2026-12-15 → 2026-12-16).

---

## 1. Original Founder Brief & Requirements (2026-12-15)

The founder (an AI PM building with AI coding agents) kicked off the project with a detailed specification for a **category-defining, local-first, open-source alternative to Fantastical, Notion Calendar, Morgen, and BusyCal**:

- **Non-negotiable principles:**
  1. **Local-first:** Encrypted local database on device; 100% usable offline; opportunistic sync.
  2. **Near-zero server cost:** No hosted DB, no user accounts on founder infrastructure, no user content on founder servers.
  3. **Bring your own AI (BYO-AI):** Optional local models (Ollama/LM Studio) or user's own API keys; core calendar & NLP must work 100% offline with zero AI.
  4. **Bring your own keys for paid external data:** Free open sources where possible (Open-Meteo for weather).
  5. **Open source (MIT core initially):** MIT/Apache-2.0 deps; flag any copyleft before adding. *(Later pivoted commercially to paid-only \$20/yr in `D-015`/`D-016`; license decision pending founder confirmation.)*
  6. **Privacy by default:** Zero telemetry unless opted-in; tokens/keys exclusively in OS keychain.
  7. **Keyboard-first & fast:** Native feel, 60/120 fps, strict 100k-event performance budgets (`< 1s` cold start, `< 50ms` view switch/search, `< 150 MB` idle RAM).
  8. **Original identity:** Learn from Fantastical/Cron/Morgen/BusyCal, never copy names/branding/layouts.
- **Explicit known traps flagged from day 1:** Avoid Gmail API restricted scopes (expensive annual CASA audit); plan around Google OAuth verification & quotas; zero-server booking links; awake-only local busy mirroring transparency; avoid legacy Microsoft EWS (use Graph); never hand-roll recurrence or timezone math.

---

## 2. Main Build Phases (Dated Timeline)

### 2026-12-15 — Pre-Phase 0 & Phase 0: Research (`docs/RESEARCH.md`)
- Created `AGENTS.md` and `docs/DECISIONS.md`.
- Researched Fantastical, Notion Calendar, Morgen, BusyCal, Amie, Cron history, Apple Calendar, Google Calendar, Outlook, Reddit/HN user complaints, OSS landscape, and 2026 API constraints.
- Corrected initial hypotheses (e.g., Fantastical Windows exists but lags; Morgen removed free tier; Amie pivoted to AI notes; discovered Google's May 2026 quota cap and Microsoft Graph's 2026 `calendarView/delta` infinite pagination loop bug).
- Proposed 5 original conflict-free product names: **Diurn**, Daynotch, Kairic, Calstone, Quoin.

### 2026-12-15 — Phases 1–5 Planning (`docs/PRD.md`, `UX.md`, `DESIGN_SYSTEM.md`, `ARCHITECTURE.md`, `BUILD_PLAN.md`, `docs/adr/ADR-001..005`, `prototype/index.html`)
- Founder instructed: *"Start Building all things phase wise.. dont stop. Make for both mac and windows, use the top 3 most used calendar apps as priority, v1 open source BYO etc, open core or whatever you recommend after that."*
- Adopted working name **Diurn**; locked Top-3 providers (Google Calendar, Microsoft 365/Outlook, Apple iCloud/CalDAV).
- Authored full PRD, UX flows, WCAG 2.2 AA design system, clickable static prototype (`prototype/index.html`), 5 Architecture Decision Records (Tauri 2, SQLite/SQLCipher/FTS5, Sync Engine, `jiff`+`rrule`, Deterministic NLP + BYO-AI), and 6-milestone build plan.

### 2026-12-15 (`e5d392f`) — Core Build, Desktop Shell, Gen-Z UI, QA Suites & Website v1
- Built **`crates/diurn-core`**: SQLite/WAL/FTS5 storage (`db/mod.rs`), `jiff`+`rrule` time & recurrence engine (`time/mod.rs`), deterministic offline NLP (`nlp/mod.rs`) passing **520/520 (100.00%)** golden tests including Indian English idioms, multi-provider sync engine + 3-way merge + Busy Mirroring (`sync/mod.rs`), BYO-AI (`ai/mod.rs` + `prompts/nl_fallback_v1.toml`), tasks (`tasks/mod.rs`), video detector (`video.rs`), Open-Meteo weather (`weather.rs`).
- Built **`src-tauri/`**: Tauri 2 desktop shell scaffold with OS keychain wrapper (`keychain.rs`), tray builder, and typed IPC commands (`lib.rs`).
- Built **`src/`**: React 19 + TypeScript UI with neo-tactile Gen-Z design ("Midnight Neon" & "Daybreak Pop" + 4 Accent Vibes), 3-step onboarding wizard, Focus Energy meter, Day/Week/Month/Agenda views, live NLP bar, Command Palette, `?` shortcuts cheat sheet, Conflict Resolver, and tabbed Settings.
- Built **`website/`** v1 + `.github/workflows/{ci,pages,release}.yml`.
- Added 25 Rust tests (including 8 QA edge-case tests) and 7 React Vitest tests.

### 2026-12-15 (`a03e044`) — Live Browser Visual QA Pass
- Ran automated browser visual inspection on both app and website; caught and fixed **8 visual polish issues** (`$0` counter prefix, `.dmg` `<code>` styling, rotating FAQ `+`, 30-min inline chip, single-line `.ev-meta`, 712px sidebar spacing, Join Call banner clearance, unified `2m` countdown, `nowrap` `<kbd>`).

### 2026-12-16 (`7b8cba2`, `2a3e7ab`) — Zero-Friction Switching & Top 2 High-Impact Differentiators
- Founder asked to eliminate switching friction from existing calendar apps and add the top 2 highest-impact ideas without cluttering the core canvas.
- Built **`migration.rs` + `ImportSwitchModal.tsx`**: drag-and-drop `.ics`/`.csv` import with dry-run deduplication preview, one-click **Undo Import**, portable `.ics` export (zero lock-in), and keyboard muscle-memory presets (`Diurn`, `Google / Notion`, `Fantastical / Apple`).
- Built **Focus & Meeting Guardrails** (`guardrails.rs`): surfaced subtly inside Today's Energy card and Propose Times slot shielding.
- Built **100% Offline Travel & Booking Confirmation Parser** (`travel.rs`): embedded directly inside the Magic NLP Bar to extract flights/PNRs, hotels, trains, and restaurants with zero Gmail API access.

### 2026-12-16 (`fb04c0e`) — Plain-English De-Jargoning & \$5/yr Pivot
- Founder pointed out excessive developer jargon across the UI and website (e.g., `REST v3 syncToken + BYO OAuth Client ID`) and asked to set pricing at \$5/yr after checking marginal download costs (verified \$0.00 marginal download/infra cost).
- Scrubbed technical acronyms from user-facing UI and website; tucked optional custom Google OAuth key under a collapsed `Advanced (Developers)` drawer.

### 2026-12-16 (`b0f20df`) — Consumer Redesign (SuperCmd Hierarchy), 4 Custom Illustrations, 15-Day Trial & Polar.sh
- Founder issued a major product & commercial pivot:
  - **No free core** — all users get a **15-day free trial linked to email ID**, then pay annually.
  - **First 100 users get 50% off** (`FIRST100`).
  - Use **Polar.sh** (`https://polar.sh/checkout/`) for checkout and license keys.
  - Restructure `website/` to follow **`supercmd.sh`'s information hierarchy** (without copying its UI/brand), with richer animations and eye-catching non-tech imagery.
  - Make the entire app and website 100% friendly for everyday non-tech users.
- Generated 4 custom 3D glass lifestyle illustrations (`website/assets/{everyday-life,privacy-mirror,travel-itinerary,calm-focus}.jpg`), rebuilt `website/` with SuperCmd-inspired hierarchy + interactive 15-day email trial & Polar checkout modals, added `src/components/TrialLicenseModal.tsx` and top-bar trial pill, and replaced developer sample events/tasks with everyday life plans (*Dinner with Mom*, *Dentist Appointment*, *Book flights for Goa weekend*, etc.).

### 2026-12-16 (`b227974`) — Pricing Updated to \$20/yr (\$10/yr for First 100 Users)
- Founder updated pricing to **\$20/year** regular price, with the **first 100 users getting 50% off at \$10/year** (`FIRST100`) after the 15-day email free trial. Updated across website, desktop app, `DECISIONS.md` (`D-016`), and previews.

---

## 3. Pivots, Abandoned Experiments & Features Cut from Scope

| Category | Item | Why |
| :--- | :--- | :--- |
| **Commercial Pivot** | MIT Free Core + \$49 one-time Pro → \$5/yr Pro → **Paid-only \$20/yr (\$10/yr First 100) + 15-day email trial via Polar.sh** | Founder chose clean paid-only consumer pricing with low-friction 15-day trial and 50% launch offer rather than maintaining a split free/pro codebase. |
| **Audience Pivot** | Power-user / developer-facing copy → **Everyday non-tech consumer copy & lifestyle visuals** | Jargon (`REST v3`, `FTS5`, `SQLCipher`, `Homebrew`, `BYO-AI`) alienated non-technical users. |
| **Abandoned / Superseded** | `prototype/index.html` (Phase 3 static prototype) | Superseded once React 19 UI (`src/`) was built; kept in repo only for historical reference. |
| **Rejected Early** | Gmail API scanning for travel confirmations | Restricted Google OAuth scope requires expensive annual CASA third-party security audit; replaced by 100% offline paste parser (`travel.rs`). |
| **Rejected Early** | Microsoft Exchange Web Services (EWS) | Retired by Microsoft; committed to Microsoft Graph v1.0 only. |
| **Rejected Early** | `ical.js` (MPL-2.0) | Weak-copyleft license avoided in favor of MIT/Apache-2.0 Rust crates (`rrule`, `jiff`, custom ICS parser). |
| **Cut from v1.0 (Deferred to v1.x/v2)** | Linear / Jira / Notion task sync; Auto-time-blocking & dynamic reflow; Public booking links (Cal.com / 1-click user Cloudflare Worker); Local MCP server; Smart travel-time buffers (MapKit / Google Maps); Raycast/SuperCmd extension; Linux builds; iOS / Android / Apple Watch / macOS Widgets / Siri App Intents; E2EE multi-device settings sync. | Scoped out of v1.0 to avoid bloat and ship a rock-solid desktop calendar first. |

---

## 4. Product Ideas & Feature Wishlist Discussed (Including Unbuilt)

1. **Public zero-server booking links:** (a) static availability page on user's GitHub/Cloudflare Pages with email requests, (b) 1-click deploy of a tiny open-source Cloudflare Worker to the user's own account, or (c) Cal.com integration. *(Unbuilt)*
2. **24/7 Busy Mirroring while laptop sleeps:** Optional user-deployed Cloudflare Worker running the mirroring loop when desktop is offline. *(Unbuilt)*
3. **Deterministic Auto-Time-Blocking & Dynamic Reflow:** Slot unscheduled tasks into free gaps by priority, due date, and energy preference (deep work mornings, admin afternoons) and auto-reflow when a meeting overruns. *(Unbuilt)*
4. **Smart Travel Buffers:** Driving/transit time calculation between in-person events (Apple MapKit on macOS; BYO maps key on Windows) with automatic before/after buffers and late-arrival warnings. *(Unbuilt)*
5. **Live Flight Status & `.eml`/PDF/Screenshot Itinerary Parsing:** Drag-and-drop PDF boarding passes or `.eml` files + optional user-supplied flight status API key. *(Text paste built; `.eml`/PDF/live status unbuilt)*
6. **OS Focus Mode & Geofence Calendar Set Auto-Switching:** Automatically switch to *Work Mode* at office or during macOS Work Focus. *(Unbuilt)*
7. **Recurring Series Carrying Meeting Notes + Google Docs / Notion Links:** Schema field `series_uid` and `linked_urls` exist in `event_notes` (`db/mod.rs:969`), UI wiring unbuilt.
8. **Ecosystem Extensions:** macOS Widgets, Siri/App Intents, Apple Watch complication, Raycast/SuperCmd extension, `diurn://` deep links, Local Loopback MCP server for AI agents. *(Unbuilt)*
9. **Year View & Timeline Scrubber / Mini-Map:** Mentioned in original kickoff brief. *(Unbuilt)*
10. **Mobile Companions:** iOS first, then Android, then Linux & Web. *(Unbuilt)*

---

<!-- SOURCE: Supporting File 5: TODO / FIXME / HACK / XXX Scan (`docs/handover/TODO_SCAN.md`) -->

# Codebase `TODO` / `FIXME` / `HACK` / `XXX` Scan (`docs/handover/TODO_SCAN.md`)

> Executed on **2026-12-16** across `crates/`, `src/`, `src-tauri/`, `website/`, `prompts/`, and `.github/` at commit `b227974`.

## 1. Exact Scan Commands & Findings

### Strict Case-Sensitive Scan (`TODO`, `FIXME`, `HACK`, `XXX`, `todo!()`, `unimplemented!()`)
Command run:
```bash
rg -n "(TODO|FIXME|HACK|XXX|unimplemented!|todo!)" crates/ src/ src-tauri/ website/ prompts/ .github/
```
**Result: 0 real code `TODO` / `FIXME` / `HACK` / `XXX` / `todo!()` / `unimplemented!()` markers.**

*(The only string hits matching `TODO` or `XXXX` are intentional product constants/placeholders:)*
- `src/lib/migration.ts:31`: `export const SAMPLE_CSV_TODOIST = ...`
- `src/components/ImportSwitchModal.tsx:6,203`: imports/uses `SAMPLE_CSV_TODOIST`
- `src/components/TrialLicenseModal.tsx:192`: `placeholder="DIURN-XXXX-XXXX-XXXX"` (license key input placeholder)

### Case-Insensitive `"todo"` Hits (All Intentional Feature Strings — Not Code TODOs)
- `crates/diurn-core/src/db/mod.rs:987`: `status TEXT NOT NULL DEFAULT 'todo',`
- `crates/diurn-core/src/tasks/mod.rs:84`: `"todo".into()`
- `crates/diurn-core/src/migration.rs:341`: `status: "todo".into(),`
- `crates/diurn-core/src/nlp/mod.rs:119`: `task_prefix: Regex::new(r"(?i)^\s*(?:todo|task|reminder)\s*:\s*|^\s*remind\s+me\s+to\s+").unwrap(),`
- `crates/diurn-core/tests/golden_nlp.rs:89,252`: golden test phrases starting with `"todo: "`
- `src-tauri/src/lib.rs:119`: `status: "todo".into(),`
- `src/lib/ipc.ts:58`: `consume(/^\s*(?:todo|task|reminder)\s*:\s*|^\s*remind\s+me\s+to\s+/i, ...)`
- `src/components/OnboardingWizard.tsx:32`: `'todo: Book anniversary table by Fri 5pm /Personal',`
- `website/index.html:113`: `data-phrase="todo: Book anniversary table Fri 5pm /Personal"`
- `website/app.js:105,108`: `if (/^\s*todo:/i.test(text))`

---

## 2. Implicit Stubs, Placeholders & Hardcoded Hacks (What SHOULD Have Had `TODO`s!)

Because the codebase has zero explicit `TODO` comments, the incoming engineering partner should treat the following concrete code locations as the real `TODO` / `FIXME` backlog:

| File & Line | Category | What Is Stubbed / Hardcoded / Needs Fixing |
| :--- | :--- | :--- |
| `src/App.tsx:33-81` | `FIXME` (Blocker) | Hardcoded `DAYS` (Dec 14–20, 2026), `INITIAL_EVENTS`, `INITIAL_TASKS`, `INITIAL_CALENDARS`, `INITIAL_SETS`, `INITIAL_PROVIDERS`. |
| `src/App.tsx:220` | `FIXME` (Blocker) | `void invokeTauri('bootstrap').catch(() => {});` discards payload; UI never hydrates from SQLite. |
| `src/App.tsx:91-94,529-539` | `HACK` | Hardcoded `PST = IST - 13.5h` (ignores DST) and Command Palette TZ converter only supports `PST to IST`. |
| `src/App.tsx:481-485` | `HACK` | `Mod+Shift+J` shows stale hardcoded toast `"Launching Zoom deep link for Product Architecture Review..."` and never opens a URL. |
| `src/App.tsx:496-505` | `FIXME` | `Escape` handler omits `setTrialModalOpen(false)`. |
| `src/App.tsx:520,568,627` | `HACK` | Hardcoded `"Tue, Dec 15, 2026"`, `"December 2026"`, and `"⏱ 2m"` countdown. |
| `src/components/TrialLicenseModal.tsx:16,46-54` | `FIXME` (Blocker) | Placeholder `https://polar.sh/checkout/` URL; `handleActivate` only checks `clean.length >= 8` instead of calling Polar's `/validate` & `/activate` API. |
| `src/components/SettingsModal.tsx:379-385` | `FIXME` | `Store Key` sets boolean `apiKeySet: true` and drops the API key without calling `save_account_secret`. |
| `src-tauri/src/lib.rs:458-495` | `FIXME` | Tray `"quick_add"` menu item is a no-op (`_ => {}`); `tauri-plugin-global-shortcut` never initialized; no background sync or notification scheduler; `SyncEngine::sync_calendar` never called. |
| `src-tauri/src/keychain.rs:39` | `FIXME` (Security) | DB encryption key generated from two `Uuid::now_v7()` values instead of 256-bit `OsRng`. |
| `src-tauri/Cargo.toml:16` | `FIXME` (Security) | `diurn-core` imported with default `sqlite-bundled` feature instead of `sqlcipher` (DB stored unencrypted). |
| `src-tauri/tauri.conf.json:26,31,36` | `FIXME` (Blocker) | Missing `bundle.icon` + `src-tauri/icons/`; `macOS.entitlements: null`; CSP `connect-src` excludes `https://api.polar.sh`. |
| `crates/diurn-core/src/sync/mod.rs:1250-1274` | `FIXME` | `CalDavAdapter::list_calendars` is a stub returning 1 hardcoded calendar (no WebDAV `PROPFIND`). |
| `crates/diurn-core/src/sync/mod.rs:1358,1399,1470` | `FIXME` | CalDAV `pull_delta` ignores deletion tombstones; HTTP 412 bypasses 3-way merge; `parse_ics_dt` forces timed events to UTC `Z` ignoring `TZID`. |
| `crates/diurn-core/src/tasks/mod.rs:34` | `FIXME` | `TodoistAdapter` points to deprecated `https://api.todoist.com/rest/v2`. |
| `crates/diurn-core/src/db/mod.rs:62-65` | `FIXME` | No `PRAGMA user_version` schema migration mechanism yet (`SCHEMA_V1` only). |
| `crates/diurn-core/tests/perf_100k.rs:100` | `FIXME` | Hard `50 ms` debug assertion flakes under CPU load (measured `67.12 ms` debug concurrent vs `13.91 ms` release). |
| `website/index.html:649-650,689` | `FIXME` (Blocker) | Placeholder `https://github.com/jokarsv1/diurn/releases` and `https://polar.sh/checkout/` URLs. |
| `.github/workflows/ci.yml:36,58` & `release.yml:29` | `FIXME` | Pins `pnpm` v10 instead of local `pnpm` v12; `release.yml` has no Apple signing/notarization secrets or Windows Authenticode config yet. |

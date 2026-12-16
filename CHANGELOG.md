# Changelog

All notable changes to **Diurn** will be documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed
- v1 is now macOS-only (universal: Apple silicon + Intel); Windows builds removed from CI and release workflows (D-017).
- Fonts are bundled with the app instead of loaded from Google Fonts, so the app makes no network calls on launch.
- CI runs the 100k-event performance test in release mode (fixes a flaky debug-mode failure) and uses the pnpm version pinned in `package.json`.

### Added
- **Your real calendars (M1):** Diurn reads and writes the calendars already on your Mac (iCloud, Google, Exchange and others) through Apple's EventKit. A "Connect calendars" card asks for permission once; denied or add-only access shows a button to System Settings. Calendars you hide are remembered.
- Quick add (the magic bar) saves straight into your Mac calendar, using the offline Rust parser for dates such as "lunch with Priya Fri 1pm".
- Editing an event's title or notes in the inspector saves back to the calendar; Delete removes the event (one occurrence of a repeating event). Read-only calendars can't be edited.
- Real dates everywhere: the week view opens on the current week, with ‹ › buttons, ← → (or J/K) and T for Today. Month, day, agenda, mini-month and week number all follow real dates. All-day events show under the date.
- The grid covers the full day and opens scrolled to 7:30 AM; the now-line follows the clock.
- The join banner, menu-bar popover and ⌘⇧J use your actual next meeting and open its Zoom, Meet, Teams or Webex link.
- Time-zone columns use your Mac's zone plus a second zone, with correct daylight-saving offsets.
- Tauri capabilities file (opener limited to https, mailto, Zoom/Teams links and System Settings), `Info.plist` calendar usage text, and calendar entitlement.
- Original Diurn app icon (`design/app-icon.svg`) and generated macOS icon set.
- `@tauri-apps/cli` and a CI job that builds an unsigned test DMG for macOS on every push to `main`.

### Fixed
- Escape now closes the trial and licence dialog.
- Website on phones: the page no longer scrolls sideways (the top bar was wider than the screen). Phone layout reworked: one button in the top bar, full-width buttons, a two-column offer grid, a sideways-scrolling demo week, two-per-row feature tiles, a pinned first column in comparison tables, and a bottom-sheet checkout.
- Website copy now matches the Mac-only app: no Windows or email-trial claims, calendars come from macOS, and it says the app is open source.

### Added (website)
- Pricing section with both plans: Yearly ($20/yr, $10/yr for the first 100 with FIRST100) and Lifetime ($49 once). The checkout pop-up lets visitors switch plans; until the Polar links are added in `website/app.js`, its button opens the free trial instead.
- Website deploy: Pages actions upgraded to current versions (the old pair could not find each other's upload).
- The browser preview is labelled "Demo data" and its sample events sit on today instead of a fixed December week.

## [0.1.0] - 2026-12-15

### Added
- **Planning & Architecture (`docs/`):** Completed Phases 0–5 deliverables (`RESEARCH.md`, `PRD.md`, `UX.md`, `DESIGN_SYSTEM.md`, `ARCHITECTURE.md`, `BUILD_PLAN.md`, `DECISIONS.md`, and `adr/ADR-001` through `ADR-005`) plus clickable static prototype (`prototype/index.html`).
- **Local-First Encrypted Data Layer (`crates/diurn-core/src/db`):** SQLite WAL database with optional SQLCipher encryption at rest (`--features sqlcipher`), FTS5 full-text search triggers, atomic transactional outbox, calendar sets, tasks, meeting notes, busy-mirror rules, and conflict parking.
- **Time & Recurrence Engine (`crates/diurn-core/src/time`):** IANA timezone and RFC 5545 recurrence engine built on `jiff` + `rrule` with DST gap/fold disambiguation, EXDATE & exception overrides, `"this and following"` series splitting, floating/all-day travel preservation, and multi-timezone Propose Times formatting.
- **100% Offline Deterministic NLP (`crates/diurn-core/src/nlp`):** Sub-millisecond on-device parser supporting US/UK/Indian English idioms (`tmrw`, `day after tomorrow`, `half past 4`, `DD/MM`), time ranges, durations, recurrences (`every other Tuesday until March`), alerts, video providers, `/Calendar`, `todo:`, locations, attendees, byte-span highlighting, and false-positive span dismissal. Achieved **100.00% (520/520)** pass rate at **0.494 ms/phrase**.
- **Top-3 Sync Engine (`crates/diurn-core/src/sync`):** Unified `CalendarProvider` trait with adapters for **Google Calendar REST v3** (`syncToken` incremental sync, BYO OAuth Client ID), **Microsoft Graph v1.0** (`delta` + `ImmutableId` + infinite `$skiptoken` loop fingerprint guard; zero EWS), **Apple iCloud / generic CalDAV** (RFC 4791/6578 `sync-collection` + ETag), and read-only ICS feeds. Includes offline outbox draining with exponential backoff, 3-way field merge, conflict parking, and bidirectional private **Busy Mirroring** with ping-pong loop guard.
- **BYO-AI, Tasks, Video & Weather (`crates/diurn-core/src/`):** Disabled-by-default BYO-AI provider switch (Ollama, LM Studio, OpenAI-compatible, OpenAI, Anthropic, Gemini, OpenRouter) using versioned prompt `prompts/nl_fallback_v1.toml`; Todoist adapter + atomic task time-blocking; 50+ video conferencing link detector with native Zoom/Teams deep links; free Open-Meteo 7-day weather adapter.
- **Cross-Platform Desktop Shell (`src-tauri/`):** Tauri 2 shell targeting **macOS** (`.app`/`.dmg`, Keychain, Menu Bar) and **Windows** (NSIS/MSI, Credential Manager, System Tray) with strict CSP and typed IPC bridge.
- **Keyboard-First Gen-Z React 19 UI (`src/`):** Neo-tactile Midnight Neon & Daybreak Pop themes with 4 live Accent Vibes, interactive 3-step `< 60s` Onboarding Wizard, Focus Energy meter, Day/Week/Month/Agenda views, multi-timezone gutter, live NLP bar with pop-in token pills, inline event editing & emoji badges, Delete + Undo toast, one-click `+ Grid` + drag-and-drop task time-blocking, `Cmd/Ctrl+K` Command Palette with inline TZ conversion, `?` keyboard shortcuts cheat sheet, side-by-side Sync Conflict resolver, tabbed Settings (Top-3 Accounts + BYO OAuth, Busy Mirroring, BYO-AI, Vibe/Layout), and WCAG 2.2 AA Okabe-Ito palettes.
- **Zero-Friction Switch & Transfer (`crates/diurn-core/src/migration.rs`, `src/components/ImportSwitchModal.tsx`):** Drag-and-drop `.ics`/`.csv` importer for Fantastical, Google Calendar, Apple Calendar, Outlook, Notion Calendar, and Todoist with dry-run deduplication preview, one-click **Undo Import**, portable RFC 5545 `.ics` backup export (zero lock-in), and **Keyboard Muscle-Memory Presets** (`Diurn`, `Google / Notion (C, 1-4)`, `Fantastical / Apple`).
- **Top 2 High-Impact Differentiators (Non-Clutter Integration):**
  - **Focus & Meeting Guardrails (`crates/diurn-core/src/guardrails.rs`):** Daily meeting caps, protected deep-work floors, and Friday afternoon cutoffs integrated subtly into Today's Energy and Propose Times slot shielding.
  - **100% Offline Travel & Booking Confirmation Parser (`crates/diurn-core/src/travel.rs`):** Zero-Gmail-API extraction of flights (`6E 214 BLR → DEL`, PNR), hotels, trains, and restaurant confirmations directly inside the existing Magic NLP Bar.
- **Deep QA, Verification & GitHub Pages Launch Site (`crates/diurn-core/tests/qa_edge_cases.rs`, `crates/diurn-core/tests/migration_guardrails_travel.rs`, `website/`, `.github/workflows/`):** 29 Rust tests (520-phrase golden NLP, 100k perf, DST/RRULE props, sync fault harness, QA edge cases, migration/guardrails/travel), 10 React QA/E2E Vitest suites, scroll-animated product & download website (`website/`), automated GitHub Pages deployment (`pages.yml`), and macOS/Windows Tauri release workflow (`release.yml`).

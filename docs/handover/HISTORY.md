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

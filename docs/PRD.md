# Phase 1: Product Requirements Document (`docs/PRD.md`)

**Working Product Name:** **Diurn** *(tentative — selected from Phase 0 clean shortlist; configurable until founder locks trademark/domain)*  
**Version:** 1.0  
**Last Updated:** 2026-12-15  
**Target v1 Release Window:** 6–8 weeks (1 founder + AI coding agents)  
**Target v1 Platforms:** **macOS** (Apple Silicon & Intel, macOS 13+) and **Windows** (Windows 10/11 x64/ARM64)

---

## 1. Problem Statement & Vision

### The Problem
Calendar power users who juggle multiple accounts (work Google/Microsoft 365 + personal iCloud/Google) face an unacceptable choice in late 2026:
1. **Pay steep recurring SaaS subscriptions** — Fantastical (\$57–\$90/yr, no Android/Linux, no task time-blocking), Morgen (\$180–\$360/yr after killing its free tier), or Amie (\$240–\$300/yr after pivoting to AI meeting notes).
2. **Accept cloud lock-in & missing fundamentals** — Notion Calendar is free and attractive, yet still lacks natural-language entry, CalDAV/ICS support, non-Notion tasks, and true offline-first reliability.
3. **Settle for OS-locked or dated defaults** — BusyCal is Apple-only with a cluttered UI; Apple Calendar and Google Calendar lack universal task time-blocking, private cross-account busy mirroring, and cross-platform native desktop speed.

No polished, local-first, open-source desktop calendar exists that combines **Fantastical-grade natural-language entry**, **Cron/Notion Calendar keyboard speed & multi-timezone ergonomics**, **Morgen-style task time-blocking**, and **BusyCal-level local ownership** across **macOS and Windows**.

### Product Vision
**Diurn** is a local-first, open-source calendar for macOS and Windows that stores all data encrypted on your device, syncs directly with **Google Calendar**, **Microsoft 365 / Outlook**, and **Apple iCloud / CalDAV** (zero founder cloud servers), enters events in plain English completely offline, protects your focus time, and lets you plug in your own AI models only when you want them.

---

## 2. Target Users & Personas

### Persona 1: Aarav — Startup Founder & AI PM (Primary Anchor)
- **Context:** Runs macOS at work and occasionally Windows; manages 3 calendars (Work Google Workspace, Personal iCloud, Advisor/Side-Project Gmail) + Todoist/Linear tasks. Travels between Bengaluru (IST), London (GMT/BST), and San Francisco (PST/PDT).
- **Jobs to Be Done:**
  - *Capture* meetings & tasks in < 3 seconds via keyboard without touching a mouse (`"Sync with Priya next Thu 3pm-4pm on Zoom /Work"`).
  - *Prevent* colleagues from booking over personal appointments without exposing titles (`"Doctor"` → private `"Busy"` block on Work).
  - *Join* the next video call in 1 click from anywhere on the OS.
  - *Plan* his day on flights with zero Wi-Fi and search 5+ years of meeting history instantaneously.

### Persona 2: Elena — Distributed Engineering Manager (Cross-Platform / Enterprise)
- **Context:** Corporate Windows 11 laptop with Microsoft 365 (Outlook) + personal MacBook/iPhone with iCloud. Leads engineers across Berlin, Bengaluru, and New York.
- **Jobs to Be Done:**
  - *Coordinate* across 3 pinned time-zone columns simultaneously without mental offset math or DST mistakes.
  - *Switch* between `Work`, `Personal`, and `Hiring` calendar sets in one keystroke.
  - *Keep* local markdown meeting notes tied to recurring 1:1 series without uploading company notes to a third-party SaaS.

### Persona 3: Marcus — Independent Consultant & Freelancer
- **Context:** Windows desktop + Google Calendar + client M365 calendars + CalDAV (Fastmail). Paid \$57/yr for Fantastical or \$180/yr for Morgen and resents rising SaaS taxes.
- **Jobs to Be Done:**
  - *Share* clean availability snippets (`"Propose Times"`) directly in email without paying for Calendly or exposing all calendar details.
  - *Drag* tasks from Todoist/Google Tasks onto empty calendar slots to realistic time-block billable work.
  - *Own* his calendar archive forever in an open, inspectable, encrypted local store.

### Persona 4: Priya — Graduate Researcher / Power Student
- **Context:** MacBook Air + Linux/Windows lab workstation; Google Calendar + university ICS class feeds + local tasks.
- **Jobs to Be Done:**
  - *Overlay* read-only ICS lecture/exam feeds with personal study blocks and deadlines.
  - *Use* a fast, free, zero-telemetry open-source app that respects battery and RAM (< 150 MB idle).

---

## 3. Core End-to-End User Journeys

| # | Journey | Trigger | Key Steps | Target Outcome & Time |
| :--- | :--- | :--- | :--- | :--- |
| **J1** | **First Launch & Account Connection** | User installs & opens Diurn | 1. Welcome screen (local-first promise, zero account signup). 2. Choose primary provider(s): **Google** (OAuth PKCE / BYO Client ID), **Microsoft 365 / Outlook** (Graph OAuth PKCE), **iCloud** (EventKit on macOS or App-Specific Password CalDAV on Windows/macOS), or **Local-Only** mode. 3. Optional secondary timezone & theme pick. 4. Immediate incremental sync populates Week view. | First synced calendar visible & interactive in **< 2 minutes** (or < 10 seconds in local-only mode). |
| **J2** | **Daily Planning** | Start of workday (`Cmd/Ctrl+1` or Today view) | 1. Glance at today's agenda, weather badge (Open-Meteo), and free focus gaps. 2. Review due/unscheduled tasks in collapsible Task Rail. 3. Drag tasks onto free time slots (auto-snaps to 15 min). 4. Switch to `Work` Calendar Set (`Cmd/Ctrl+Shift+1`) to reduce visual noise. | Realistic time-blocked day built in **< 90 seconds**. |
| **J3** | **Quick Event Entry (Offline NLP)** | Global hotkey (`Cmd/Ctrl+Shift+N`) or in-app `N` / `C` | 1. Type `"Design review with Priya next Thu 3pm-4pm on Meet /Work remind 10m"`. 2. Live inline token chips highlight title, date, time range, attendees, conference badge, target calendar, and alert in < 10 ms. 3. Press `Enter`. 4. Optimistically written to SQLite + outbox; synced when online. | Event created accurately in **< 4 seconds**, 100% offline. |
| **J4** | **Joining a Video Call** | 5 min before meeting | 1. Menu-bar / system-tray countdown turns active (`"Sync w/ Priya · in 2m"`). 2. Floating non-intrusive Join Banner appears (or hit global shortcut `Cmd/Ctrl+Shift+J` / `Cmd+K → Join next call`). 3. Single click launches Zoom/Meet/Teams/Webex native app or browser URL. | Zero tab hunting; **1 click or 1 keystroke** to join. |
| **J5** | **Time-Blocking Tasks** | Unscheduled task needs focus time | 1. Open Task Rail (`T`). 2. Filter by source (Local, Apple Reminders, Google Tasks, Todoist). 3. Drag task onto Week/Day grid (or select task + press `B` to schedule next free slot). 4. Resize block duration directly on grid; completing block checks off source task. | Seamless two-way link between task list and calendar time. |
| **J6** | **Travelling Across Time Zones** | Flight booked or OS timezone changes | 1. Pin secondary/tertiary TZ columns in Week/Day gutter (e.g., `IST`, `PST`, `GMT`). 2. Open Quick TZ Converter in `Cmd+K` (`"3pm PST in IST"`). 3. On OS timezone change, non-intrusive banner offers `"Switch display timezone to Europe/London? (Home: Asia/Kolkata)"` while preserving IANA event anchors and floating events. | Zero missed calls across DST & travel transitions. |
| **J7** | **Sharing Availability (Zero-Server)** | Client/colleague asks `"When are you free?"` | 1. Press `P` (Propose Times) or `Cmd+K → Propose Times`. 2. Drag across 2–5 open slots on the Week grid (respecting all visible/selected calendars & focus guardrails). 3. Choose target timezone(s) & format. 4. Copy crisp plain-text/Markdown availability snippet to clipboard (e.g., `Thu Dec 17 · 3:00–4:00 PM IST (9:30–10:30 AM GMT)`). *(In v1.x: also copy Cal.com link or self-hosted Cloudflare Worker booking URL.)* | Professional multi-TZ availability sent in **< 15 seconds** with **zero founder server**. |

---

## 4. Scope by Release (MoSCoW)

### Priority Order of Calendar Providers (Founder Mandate)
1. **Google Calendar** (Direct REST API v3, `syncToken` incremental sync, PKCE OAuth + BYO Client ID mode)
2. **Microsoft 365 / Outlook** (Microsoft Graph `calendarView/delta` + loop guard + `ImmutableId`, PKCE OAuth — zero EWS)
3. **Apple iCloud** (Native **EventKit** on macOS for zero-password setup + **CalDAV RFC 4791/6578** via `libdav` for Windows & cross-platform)
4. **Generic CalDAV** (Fastmail, Nextcloud, Radicale, Baïkal) & **Read-Only ICS / Webcal** subscriptions

### Release 1: MVP (`v1.0` — 6–8 Weeks, macOS + Windows)
*Goal: Already beats Apple Calendar, Google Calendar web, and Notion Calendar for keyboard-first power users on both macOS and Windows.*

- **MUST Have (v1.0):**
  - Local-first encrypted SQLite (`SQLCipher`) + `FTS5` instant search (< 50 ms on 100k events).
  - Two-way sync engine with offline outbox, retries, conflict detection, and fault-injected test harness for **Top 3 providers: Google Calendar, Microsoft 365 / Outlook (Graph), and Apple iCloud (CalDAV + macOS EventKit)**, plus generic CalDAV and read-only ICS feeds.
  - **100% offline deterministic NLP engine** (dates, time ranges, durations, recurrences, alerts, locations, `/Calendar`, `todo:` prefix, video-link keyword hints, US/UK/Indian English idioms) with live parsed token preview and ≥ 95% golden-set pass rate (500+ phrases).
  - Views: **Day**, **Week (customizable 3 / 5 / 7 days)**, **Month**, **Agenda/List**, plus mini-month sidebar and keyboard jump-to-date.
  - **Command Palette (`Cmd/Ctrl+K`)** and complete keyboard navigation map.
  - **Calendar Sets** (Work / Personal / Custom) with instant keyboard switching (`Cmd/Ctrl+Shift+1..9`).
  - **Multiple Time Zones:** up to 3 pinned timezone columns in Day/Week gutter + `Cmd+K` instant converter + travel timezone detection banner.
  - **Menu-Bar (macOS) & System-Tray (Windows)** countdown to next meeting, popover agenda, automatic video-link detection (50+ services), and 1-click **Join Call** floating banner + global shortcut.
  - **Task Rail & Drag-and-Drop Time-Blocking:** Local tasks + Apple Reminders (macOS EventKit) + Google Tasks + Todoist (BYO token).
  - **Local Markdown Meeting Notes** per event (carry-over link across recurring series).
  - **Zero-Server Availability Sharing:** Interactive **"Propose Times"** grid selector → formatted multi-TZ clipboard snippet.
  - **Cross-Account Private Busy Mirroring (Local Wake-Sync):** Create private `"Busy"` (or custom-labeled) shadow blocks across connected accounts while device is awake, with explicit `"Last mirrored Xm ago"` transparency indicator.
  - **BYO-AI Provider Layer (Optional):** Configurable Ollama / LM Studio / OpenAI / Anthropic / Gemini / OpenRouter endpoint used ONLY as an optional fallback for complex NL sentences and daily-briefing summarization — disabled by default, zero impact when off.
  - **Free Weather Overlay:** Open-Meteo 7-day forecast in Day/Week headers (opt-in city/coordinates, zero API key needed).
  - **WCAG 2.2 AA** accessibility, light + dark themes, comfortable + compact density, colour-blind-safe calendar palettes.

- **SHOULD Have (v1.0 if schedule permits, else v1.0.x):**
  - Event templates & custom per-event color/emoji badges.
  - Keyboard-only task time-blocking (`B` to slot into next open gap).
  - Custom URL scheme (`diurn://date/...`, `diurn://new?...`, `diurn://join`).

- **COULD Have (Deferred to v1.x — Justified Cuts):**
  - *Linear, Jira, and Notion task adapters* → Cut from v1.0 to avoid OAuth/rate-limit sprawl during the 6–8 week window; pluggable `TaskAdapter` trait makes them 2–3 day additions in v1.1.
  - *Auto-scheduling & dynamic task reflow engine + Focus Guardrails* → Cut to v1.1 so v1.0 focuses on rock-solid sync, views, and manual drag-drop time-blocking first.
  - *Booking URLs (Cal.com integration + 1-click user Cloudflare Worker)* → Cut to v1.1; `"Propose Times"` covers immediate availability sharing with zero server complexity.
  - *Local loopback MCP Server* → Cut to v1.1; builds cleanly on top of our typed Rust command layer.
  - *Travel/flight confirmation paste-to-itinerary parsing & BYO maps/travel-time buffers* → Cut to v1.2 (avoids Gmail restricted OAuth audit trap completely).
  - *Raycast / SuperCmd extension & Linux builds (`.deb`/AppImage/AUR)* → Cut to v1.1.

- **WON'T Have (Explicit Non-Goals for v1 & v1.x):**
  - Founder-hosted user accounts, cloud sync servers, or telemetry databases (violates Principle #2).
  - Gmail API email scanning (restricted OAuth scope requires annual paid CASA security audit).
  - On-premises Microsoft Exchange Server (EWS) support (legacy/enterprise-only; Exchange Online uses Graph).
  - Built-in email client or full project-management board (we integrate with task tools; we don't replace Jira/Linear/Apple Mail).
  - Team admin consoles / billing dashboards requiring hosted SaaS infrastructure.

### Release 2 (`v1.x` — Weeks 9–16)
- **MUST:** Linux builds (`.deb`, `.AppImage`, Flatpak/AUR), Local Loopback MCP Server (Claude/Cursor/local agent integration), Linear + Jira + Notion task adapters, Deterministic Auto-Time-Blocking & Focus Guardrails (`"No meetings after 4pm Fri"`, `"Max 3h calls/day"`), Cal.com integration + optional 1-click user-owned Cloudflare Worker for public booking links & 24/7 busy mirroring.
- **SHOULD:** Travel confirmation paste/drag-drop parser (`.eml`/PDF/text local or BYO-AI) + Open-Meteo destination weather, Smart travel-time buffers (Apple MapKit on macOS / BYO OpenRouteService or Google Maps key on Windows), Raycast/SuperCmd extension, OS Focus Mode / geofence calendar-set auto-switching.

### Release 3 (`v2.0` — Months 5+)
- **MUST:** iOS & Android companion apps (Tauri 2 Mobile or thin native Swift/Kotlin sharing the Rust core crate), Apple Watch complication, iOS/macOS Widgets & Siri/App Intents (thin native Swift extensions), optional E2EE peer-to-peer/BYO-S3 settings & notes sync (Calendar Sets, local notes, mirroring rules) across a user's own devices without founder servers.

---

## 5. Success Metrics (v1.0 Launch Targets)

| Category | Metric | Target | Measurement Method (Privacy-Respecting) |
| :--- | :--- | :--- | :--- |
| **Activation** | % of opted-in / beta users connecting ≥ 1 account and creating ≥ 3 events in Week 1 | **≥ 65%** | Opt-in local diagnostics or structured beta cohort feedback |
| **Retention** | Week-4 active daily usage among activated beta testers | **≥ 45%** | Opt-in cohort survey / release-check ping (strictly opt-in) |
| **NLP Quality** | Pass rate on 500+ phrase golden dataset (incl. Indian English & edge cases) | **≥ 95%** | Automated CI test suite (`cargo test` / Vitest) on every PR |
| **Sync Correctness** | Lost or duplicated events in fault-injected 2-device concurrent offline sync harness | **0** | Automated property & fault-injection CI suite |
| **Performance** | Benchmarks on 100,000 seeded events over 10 years | Cold start `< 1s`; View switch `< 50ms`; FTS5 search `< 50ms` (target `< 16ms`); Scroll `60/120 fps`; Idle RAM `< 150 MB` | Automated CI benchmark runner |
| **Onboarding** | Time from first launch to first synced week view | **< 2 minutes** | Timed usability walkthroughs (macOS & Windows) |

---

## 6. Pricing, Licensing & Packaging (Recommended Open-Core Model)

### Recommendation: **MIT Core + Fair One-Time Pro License (Zero-Server Offline Verification)**

To align with Principle #2 (zero founder servers) and Principle #5 (MIT open-source core) while capturing users fleeing \$57–\$360/yr subscriptions:

| Tier | License & Price | Included Capabilities | Rationale |
| :--- | :--- | :--- | :--- |
| **Diurn Core (Free & Open Source)** | **MIT License — \$0 forever** | Full macOS, Windows (& v1.1 Linux) app; unlimited accounts (Google, M365/Outlook, iCloud/CalDAV, ICS); encrypted SQLCipher + FTS5; 100% offline NLP; all views; Command Palette; Calendar Sets; multi-timezone columns; Menu-Bar/Tray Join-Call; local tasks + Apple Reminders + Google Tasks + Todoist drag-and-drop; local Markdown meeting notes; `"Propose Times"` snippets; Open-Meteo weather; basic manual busy mirroring. | Generous enough to beat Apple Calendar, Google Calendar, and Notion Calendar for 90% of users — drives organic GitHub/HN/Reddit adoption and contributor trust. |
| **Diurn Pro (Optional Power Upgrade)** | **One-time purchase \$49** (perpetual license + 24 months of Pro updates; optional 50% discounted renewal; **or \$29/yr** for supporters; offline Ed25519-signed license key — **no license server required!**) | Automated continuous Cross-Account Busy Mirroring + 1-click Cloudflare Worker template; Deterministic Auto-Time-Blocking & Focus Guardrails; BYO-AI advanced workflows (smart itinerary parsing from `.eml`/PDF, AI weekly review, natural-language conflict resolution); Linear/Jira/Notion enterprise task sync; Local MCP Server power presets; signed/notarized auto-updating builds & priority support. | Targets power users & founders who previously paid \$57–\$180/yr. Paid via Gumroad/LemonSqueezy/Paddle webhook that emails a signed Ed25519 license key verified 100% offline in Rust. *(Source architecture: MIT core repo + cleanly separated optional `pro/` crate or MIT-all + convenience/sponsor model — founder can finalize before v1.1 Pro launch; v1.0 ships 100% MIT Free to maximize adoption!)* |

---

## 7. Risks & Mitigations

| Risk | Severity | Impact | Mitigation |
| :--- | :---: | :--- | :--- |
| **Google OAuth verification delay (2–6 weeks) & May 2026 quota caps (10k req/min, 1M/day)** | High | Shared founder OAuth client blocked or rate-limited at scale | Ship **BYO Google Cloud OAuth Client ID** guided setup in v1.0 alongside founder OAuth submission; enforce strict `syncToken` incremental sync + jittered polling + exponential backoff. |
| **Sync bugs (lost/duplicated events or recurrence drift)** | Critical | Instant, irreversible loss of user trust | Build sync engine + mock provider fault-injection harness + `vdirsyncer-devkit` CalDAV Docker CI tests **before** UI views; store raw provider payload + immutable sync tombstones; never silently overwrite conflicting edits. |
| **Microsoft Graph `calendarView/delta` infinite pagination loop bug** | High | Sync hangs forever, burns CPU/battery & rate limits | Implement per-page ID-set fingerprint cycle detector + hard max-page circuit breaker with automatic bounded-window fallback. |
| **Cross-platform macOS + Windows UI/OS divergence** | Medium | Sluggish or non-native feel on one OS | Use Tauri 2 native window chrome, OS-specific menu bar (macOS `NSStatusItem`) / system tray (Windows `NotifyIcon`), OS keychain (`keyring` crate), and platform-aware shortcut labels (`⌘` vs `Ctrl`). |
| **Scope creep blowing past 6–8 week v1 budget** | High | Never ships a polished daily driver | Ruthless MoSCoW cuts (Linear/Jira/Notion tasks, auto-scheduler, booking worker, MCP deferred to v1.1); milestone DoD gates strictly enforced. |
| **Offline busy mirroring lag when laptop sleeps** | Medium | Colleague books over a newly created personal event while laptop is closed | Display honest `"Last mirrored X min ago"` status badge + manual `"Mirror now"` trigger in v1; offer optional zero-founder-cost user-deployed Cloudflare Worker in v1.1 for 24/7 mirroring. |

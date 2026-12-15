# Phase 2: User Experience Specification (`docs/UX.md`)

**Product:** Diurn (working name) — Local-First Desktop Calendar (macOS & Windows)  
**Last Updated:** 2026-12-15

---

## 1. Information Architecture & Navigation Model

Diurn uses a **three-zone spatial architecture** inspired by native macOS craft and modern keyboard-first editors (Linear, Superhuman, Cron), while preserving an original, calm visual identity:

```text
+-----------------------------------------------------------------------------------+
| Top Bar: [View Switcher: D W M A]  [< Today >]  [Month Year]   [Set Pill] [Sync]  |
+------------------+--------------------------------------------+-------------------+
| Left Rail (240px | Main Canvas (Fluid)                        | Right Rail (280px |
| collapsible `[`) |                                            | collapsible `]`)  |
|                  |  +--------------------------------------+  |                   |
|  - Mini Month    |  | Quick-Entry NLP Bar (always 1 key `N`)|  | Contextual Panel: |
|  - Calendar Sets |  +--------------------------------------+  |  - Tab 1: Tasks   |
|  - Accounts &    |  | All-Day Row + Weather Strip          |  |    (drag to grid) |
|    Calendars     |  +-----+--------------------------------+  |  - Tab 2: Event   |
|  - Quick Filters |  | TZ  | Time Grid / Month / Agenda     |  |    Inspector &    |
|                  |  | Gut | (60/120fps virtualized scroll) |  |    Markdown Notes |
|                  |  | ter |                                |  |                   |
+------------------+--+-----+--------------------------------+--+-------------------+
| Persistent Overlays: Cmd/Ctrl+K Command Palette | Floating Join-Call Banner       |
| OS Shell Surface: macOS Menu Bar / Windows System Tray Popover + Next-Up Countdown|
+-----------------------------------------------------------------------------------+
```

### Navigation Principles
- **Zero modal dead-ends:** Clicking an event opens the non-blocking Right Inspector (or quick popover); pressing `Esc` closes overlays step-by-step and returns focus to the grid.
- **Persistent spatial memory:** Left Rail (`[`), Right Task/Inspector Rail (`]`), active View (`1–4`), Week column count (`3`, `5`, `7`), and active Calendar Set persist locally in SQLite preferences per device.
- **No hidden chrome:** Sync status, offline indicator, and "Last mirrored" badge live quietly in the top-right status cluster — never blocking interaction, always one click away for detail.

---

## 2. Step-by-Step User Flows & Decision Points

### Flow 1: First Launch & Onboarding (< 2 Minutes to First Value)
1. **Launch (0:00):** App opens directly to a crisp, distraction-free Welcome card — *no sign-up, no Diurn account, no telemetry toggle trap*. Subtitle: *"Your calendar lives encrypted on this device. Zero cloud middlemen."*
2. **Choose Starting Path (0:10):**
   - **Connect Calendar(s)** (Primary): Cards for **Google Calendar**, **Microsoft 365 / Outlook**, **Apple iCloud**, and **CalDAV / ICS**.
   - **Start Local-Only** (Secondary link): Instant offline calendar with zero accounts (< 5 seconds to workspace).
3. **Provider Auth Branch (0:20–1:15):**
   - *Google:* Click "Connect Google" → system browser OAuth PKCE (`127.0.0.1` loopback) → return to app. Collapsible `"Advanced: Use your own Google OAuth Client ID"` drawer right on the card for zero-quota-limit power users.
   - *Microsoft 365 / Outlook:* Click "Connect Outlook / M365" → Entra ID OAuth PKCE → if corporate tenant blocks consent, show clear `"Admin approval needed"` explanation + `"Copy IT request message"` button instead of cryptic OAuth error.
   - *Apple iCloud:*
     - **On macOS:** Offer **"Connect via macOS System Calendars (Instant, no password)"** (EventKit) OR **"Direct iCloud CalDAV"** (app-specific password).
     - **On Windows:** Guided 3-step inline helper with direct link to `account.apple.com` to generate an App-Specific Password, masked input stored directly in Windows Credential Manager.
4. **Quick Preferences (1:15–1:40):** Confirm primary timezone (auto-detected), optional secondary TZ column, theme (System/Light/Dark), and density (Comfortable/Compact).
5. **First Useful Moment (1:45):** Main Week view streams in events progressively as incremental sync completes; subtle floating tip invites user to press `N` and try `"Coffee tomorrow 10am"`.

### Flow 2: Daily Planning & Task Time-Blocking
1. User hits `T` to open Task Rail (Right Panel) and `Cmd/Ctrl+Shift+1` for `Work` Calendar Set.
2. Today's view shows subtle Open-Meteo weather icon + high/low in day header and a muted "current time" indicator line.
3. User scans unscheduled tasks (grouped by Today / Overdue / Inbox / Source: Local, Reminders, Google Tasks, Todoist).
4. **Decision point — How to block time:**
   - *Pointer:* Drag task card onto the Week/Day grid → ghost preview snaps in 15-min increments, shows conflict warning border if overlapping a meeting → drop creates a linked time-block event (default 30m or task estimate) and marks task as scheduled.
   - *Keyboard:* Focus task → press `B` → highlights next conflict-free gap today → `Enter` commits.
5. Clicking the checkbox on the time-block marks both the calendar block and upstream task complete (queued in outbox if offline).

### Flow 3: Quick Event Entry (Offline Natural Language)
1. User presses `N` (in-app) or `Cmd/Ctrl+Shift+N` (global OS shortcut).
2. Input bar focuses immediately with placeholder: `e.g. "Sync with Priya next Thu 3pm-4pm on Zoom /Work remind 10m"`.
3. **On every keystroke (< 10 ms debounce):**
   - Deterministic local parser extracts typed intent: `title`, `start`, `end/duration`, `all_day`, `rrule`, `calendar`, `location`, `video_provider`, `attendees`, `alerts`, `is_task`.
   - Inline syntax highlighting colors recognized spans in the text input, while structured **Token Chips** render directly underneath (`📅 Thu, Dec 17`, `🕒 3:00–4:00 PM`, `🔁 Every Tue`, `📹 Zoom`, `📁 Work`, `🔔 10m before`).
4. **Decision points:**
   - *Ambiguity detected* (e.g., `"next Friday"` on a Wednesday, or `"5"` without am/pm): Chip renders a dotted underline + subtle `▾` pill showing the chosen interpretation (`Fri Dec 25`) with a 1-click/Tab toggle to the alternate (`Fri Dec 18`).
   - *False positive parse* (e.g., title `"Project May 5th Launch"` where `"May 5th"` shouldn't be a date): Clicking any chip or pressing `Backspace` on a selected chip **dismisses that token** and folds its literal text back into the event title.
   - *Optional BYO-AI fallback:* Only if deterministic confidence is low AND user enabled a BYO-AI provider, a subtle `✨ Refine with [Ollama/Claude]` button (`Tab`) appears — never auto-fires without consent or blocks offline entry.
5. Press `Enter` → optimistic write to SQLite + sync outbox → subtle toast with `Undo (Cmd/Ctrl+Z)`.

### Flow 4: Joining a Video Call
1. 15 minutes before any event containing a detected meeting URL (Zoom, Meet, Teams, Webex, Jitsi, Huddle, etc.), the macOS Menu Bar / Windows System Tray displays a live countdown (`"Product Review · 4m"`).
2. At T-2 min (configurable), a non-stealing floating **Join-Call Banner** slides into the top-right corner with event title, participant count, provider icon, `Join Now (⌘⇧J)` button, and `Dismiss`.
3. Clicking `Join Now` opens the deep link directly (e.g. `zoommtg://` if Zoom installed, else HTTPS URL in default browser).
4. If the event has Markdown notes attached, a secondary `Notes` button opens the event's scratchpad side-by-side.

### Flow 5: Recurring Event Editing & Exception Handling
1. User drags, resizes, or edits an instance of a recurring series.
2. **Decision dialog (keyboard-navigable `1`/`2`/`3`):**
   - `1` — **This event only** (creates an exception instance linked via `RECURRENCE-ID`).
   - `2` — **This and following events** (truncates original `RRULE` with `UNTIL` and creates a new successor series).
   - `3` — **All events in series** (updates master `RRULE` / fields).
3. Cancel (`Esc`) snaps the event smoothly back to its original position (no ghost jumps).

### Flow 6: Cross-Calendar Private Busy Mirroring
1. User opens Settings → Mirroring → adds rule: `Personal (iCloud)` → `Work (Google)`, Visibility = `Busy only (custom label: "Personal — Busy")`.
2. Engine computes diff for upcoming horizon (default 90 days) and queues shadow events tagged with hidden `X-DIURN-MIRROR-SOURCE-ID` metadata to prevent infinite ping-pong loops.
3. Top bar status popover displays `"Mirroring: Up to date · Last run 4m ago"` and explicitly warns when laptop resumes from sleep (`"Device was asleep 7h — mirroring now..."`).

### Flow 7: Proposing Available Times (Zero-Server)
1. Press `P` (or `Cmd/Ctrl+K → Propose Times`). Canvas enters **Propose Mode** (subtle teal border & top action strip).
2. User clicks/drags across 2–5 open slots on Week/Day grid (existing events across *all* accounts remain visibly shaded so double-booking is impossible).
3. Floating composer shows generated text in user's selected timezone(s) (e.g., IST + PST), editable duration/greeting, and `Copy to Clipboard (Enter)`.
4. Press `Enter` → copies snippet, exits Propose Mode, shows `"Copied 3 time slots"`.

---

## 3. Complete Screen States Matrix

Every primary screen/component MUST explicitly handle all 8 states:

| Screen / Surface | Empty | Loading | Offline | Syncing | Sync Conflict | Error | Permission Denied | First Run |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Main Calendar Grid** | Clean subtle watermark `"Clear week — press N to add"` | Skeleton time-grid shimmer (only on cold DB init; <150ms) | Quiet amber pill `"Offline · Changes saved locally"` in top bar; full CRUD enabled | Subtle rotating sync dot in top-right (non-blocking) | Amber banner `"1 sync conflict"` → opens side-by-side diff resolver (Keep Local / Keep Remote / Keep Both) | Non-blocking error toast + `"View Sync Log"` link | Per-account warning badge (`"Reconnect Google"` / `"Grant Calendar Access"`) without hiding other calendars | Guided onboarding card overlaid on blurred live grid |
| **Quick-Entry NLP Bar** | Helpful rotating example hint | Instant (<10ms local); spinner only if user clicks optional BYO-AI refine | Fully functional; hides BYO-AI cloud refine button (keeps local Ollama if reachable) | N/A (optimistic commit) | N/A | Red inline validation pill (e.g., `"End time before start time"`) with 1-click swap fix | Prompts to pick writable calendar if default calendar is read-only | First-time micro-tooltip showing `/calendar` & `remind` syntax |
| **Task Rail** | `"All caught up — press Shift+T to add a task"` | Compact skeleton rows per task source | Full CRUD on local tasks; read/queue edits on remote tasks with `"Queued"` dot | Subtle per-source refresh spinner | Conflict badge on task row with Keep Local/Remote choice | Source-level retry banner (`"Todoist rate-limited · retrying in 30s"`) | `"Token expired — update Todoist token"` inline CTA | Shows 2 sample local tasks (`"Drag me onto your calendar"`) |
| **Command Palette (`Cmd/Ctrl+K`)** | Shows Recent Actions + Suggested Commands | Instant local FTS5 (<16ms) | Full search & commands; remote-only actions dimmed with `(offline)` tag | Normal | Adds top priority command: `"Resolve 1 sync conflict"` | Inline message if action fails | Disables write commands on read-only calendars | Shows shortcut legend footer |
| **Menu-Bar / Tray Popover** | `"No more events today — enjoy your evening"` | Compact 3-row skeleton | Shows cached local events + `"Offline"` dot | Subtle dot in popover header | Small amber dot linking to main app conflict resolver | `"Sync paused — click to inspect"` | `"Grant macOS Calendar permission"` CTA | `"Connect an account to see upcoming calls"` |
| **Settings & Accounts** | `"No accounts connected (Local-only mode)"` | Spinner on provider test | Disables OAuth connect buttons with `"Connect when online"`; allows editing local prefs & Ollama | Live per-account `"Syncing 142 events..."` progress | Lists conflicted items with `"Inspect"` button | Actionable error text + raw HTTP status expandable for power users | Step-by-step OS privacy settings deep link (macOS System Settings / Entra IT text) | Highlights `"Add your first account"` |

---

## 4. Complete Keyboard Map & Command Palette (`Cmd/Ctrl+K`)

*Convention: `Mod` = `⌘` on macOS, `Ctrl` on Windows. All shortcuts disable automatically while typing in text fields except `Esc`, `Mod+K`, and `Mod+Enter`.*

### Global OS Shortcuts (Configurable)
| Shortcut | Action |
| :--- | :--- |
| `Mod+Shift+N` | Open Quick-Entry NLP window from any app |
| `Mod+Shift+J` | Join next/current video meeting immediately |
| `Mod+Shift+C` | Toggle Menu-Bar / Tray popover |

### In-App Navigation & View Shortcuts
| Shortcut | Action |
| :--- | :--- |
| `1` / `D` | Switch to **Day** view |
| `2` / `W` | Switch to **Week** view |
| `3` / `M` | Switch to **Month** view |
| `4` / `A` | Switch to **Agenda / List** view |
| `5`, `7` (in Week view) | Toggle 5-day workweek / 7-day week (also `3` for 3-day focus) |
| `T` | Jump to **Today** |
| `J` / `→` or `K` / `←` | Next / Previous period (day/week/month) |
| `G` | Jump to specific date (opens `Cmd+K` in date mode) |
| `[` | Toggle Left Sidebar (Mini-month & Calendars) |
| `]` | Toggle Right Panel (Tasks & Event Inspector) |
| `Shift+T` | Focus/Add new Task in Task Rail |
| `N` or `C` | Focus Quick-Entry NLP Bar |
| `/` or `Mod+F` | Search all events & notes (FTS5 instant search) |
| `Mod+K` | Open **Command Palette** |
| `P` | Toggle **Propose Times** availability mode |
| `Mod+Shift+1..9` | Switch **Calendar Set** (1 = All, 2 = Work, 3 = Personal, …) |
| `Mod+R` | Trigger manual incremental sync now |
| `Mod+Z` / `Mod+Shift+Z` | Undo / Redo last event create, move, resize, or delete |
| `Mod+,` | Open Settings |
| `?` | Open Keyboard Shortcuts Cheat Sheet |
| `Esc` | Close modal/palette/inspector or cancel drag/propose mode |

### Selected Event Shortcuts
| Shortcut | Action |
| :--- | :--- |
| `Enter` / `E` | Edit selected event in Inspector |
| `Backspace` / `Delete` | Delete selected event (prompts for recurring scope) |
| `J` (when event has call) | Join video call for selected event |
| `Shift+M` | Focus Markdown Meeting Notes for selected event |
| `Mod+D` | Duplicate selected event |

### Command Palette (`Mod+K`) Action Catalog
- **Create & Capture:** `New event (NLP)...`, `New task...`, `Create event from template...`
- **Navigation:** `Go to date...` (accepts NL: `"next Friday"`, `"Jan 15"`, `"in 3 weeks"`), `Go to Today`, `Switch view: Day / Week / 3-Day / 5-Day / Month / Agenda`
- **Search:** Live FTS5 search across 10 years of event titles, descriptions, locations, attendees, and Markdown notes (`< 16ms`)
- **Calendar Sets:** `Switch to Set: [All | Work | Personal | Custom...]`, `Toggle calendar: [Name]`
- **Meetings:** `Join next call ([Title])`, `Copy video link for next call`
- **Time Zones:** `Convert time...` (inline live calculator: `"3pm PST to IST"`), `Pin timezone column...`, `Switch display timezone...`
- **Availability & Mirroring:** `Propose available times...`, `Run busy mirroring now`, `Sync all accounts now`
- **Appearance & System:** `Toggle Dark / Light theme`, `Toggle Compact / Comfortable density`, `Open Settings`, `Export calendar (.ics)`, `View Sync & Conflict Log`, `Keyboard Shortcuts (?)`

---

## 5. Natural-Language Entry UX Specification

### Live Parse Anatomy
When typing: `Sync with Priya next Thu 3pm-4pm on Zoom /Work remind 10m`

1. **Inline Highlighted Input:**
   - Unmatched text → Event title (`Sync with Priya`)
   - Date/time span (`next Thu 3pm-4pm`) → Blue underline token
   - Recurrence span (`every other Tue until Mar`) → Purple underline token
   - Calendar selector (`/Work` or `#Work`) → Colored dot matching `Work` calendar
   - Video provider (`on Zoom`, `Google Meet`, `Teams`) → Teal badge
   - Alert (`remind 10m`, `alert 1h before`) → Amber badge
   - Location (`at Third Wave Koramangala`) → Neutral pin badge
   - Task prefix (`todo:` / `task:` / `remind me to`) → Converts bar mode from Event → Task

2. **Ambiguity Resolution Rules (Predictable & Transparent):**
   - **`"next [Weekday]"`:** Always resolves to the upcoming week's occurrence (configurable preference: *"Strict next week"* vs *"Nearest upcoming"* — defaults to nearest upcoming if ≥ 2 days away, with a 1-click toggle chip showing both dates).
   - **Indian English & Global Idioms (Built into Deterministic Engine):**
     - `DD/MM/YYYY` vs `MM/DD/YYYY` follows OS locale (explicit override in Settings).
     - `"half past 4"` → `16:30`; `"quarter to 6"` → `17:45`; `"15th Aug"`, `"tomorrow evening"` → `18:00`; `"EOD"` → `17:00`; `"morning"` → `09:00`; `"IST"` / `"PST"` / `"CET"` / `"GMT"` / `"SGT"` explicit TZ tokens; `"for 45 mins"` / `"for 1.5 hrs"` duration parsing.
   - **No-meridiem heuristic:** `"at 3"` during work hours defaults to `3:00 PM` (hours `1–7` → PM, `8–11` → AM) with an instant AM/PM flip chip.
   - **Correction without retyping:** Clicking any parsed chip opens a 1-click inline popover to adjust or `"Treat as title text"` (dismisses false-positive parse cleanly).

---

## 6. Accessibility (WCAG 2.2 AA)

- **Contrast:** All text meets ≥ 4.5:1 contrast (≥ 3:1 for large text and UI boundaries) in both Light and Dark themes. Event chips pair tinted surfaces with high-contrast left accent bars and dark/light adaptive ink text (never white text on pastel yellow).
- **Color-blind safety:** Calendar palette includes an **Okabe-Ito-inspired color-blind-safe default set** (distinguishable under protanopia, deuteranopia, and tritanopia) PLUS optional subtle pattern/icon markers for busy vs tentative vs mirrored blocks.
- **Keyboard & Focus:** 100% keyboard operable; visible `2px` high-contrast focus rings (`:focus-visible`); roving tabindex inside Day/Week/Month grids; proper focus trap & restoration on modals and Command Palette.
- **Screen Readers (VoiceOver on macOS, NVDA/Narrator on Windows):**
  - Semantic ARIA landmarks (`navigation`, `main`, `complementary`, `dialog`, `grid`, `gridcell`).
  - Live `aria-live="polite"` region announces live NLP parse summary, sync completion, and undo confirmations.
  - Event blocks expose full accessible labels: `"Sync with Priya, Thursday December 17, 3:00 PM to 4:00 PM, Work calendar, Zoom meeting, accepted"`.
- **Motion & Dynamic Type:** Honors `prefers-reduced-motion: reduce` (replaces spring transitions with instant opacity fades) and scales cleanly from 100% to 150% font scaling without clipping event titles.

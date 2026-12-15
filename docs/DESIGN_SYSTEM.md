# Phase 3: UI & Design System (`docs/DESIGN_SYSTEM.md`)

**Product:** Diurn (working name) — Local-First Calendar (macOS & Windows)  
**Interactive Prototype:** [`prototype/index.html`](../prototype/index.html)  
**Last Updated:** 2026-12-15

---

## 1. Design Principles

1. **Warm Precision, Not Sterile Chrome.** Time grids should feel like fine Swiss-printed stationery combined with an instrument cluster: hairline dividers, calm neutral paper/slate surfaces, crisp tabular numerals (`font-variant-numeric: tabular-nums`), and vibrant yet legible event accents.
2. **Signal Over Decoration.** Chrome recedes; your time stands forward. Every pixel in the top bar and side rails earns its space. No animated AI mascots, upsell banners, or marketing clutter.
3. **Tactile Speed (< 16 ms Feel).** Interactions respond on the next frame. Optimistic UI updates happen immediately; hover, focus, drag-snap, and live NLP chips animate with short, crisp curves (`120–180 ms`) and degrade cleanly under `prefers-reduced-motion`.
4. **Honest Local State.** Offline mode, sync queues, conflicts, and "last mirrored" timestamps are surfaced with calm clarity — never hidden behind endless spinners.

---

## 2. Design Tokens

### 2.1 Surface & Ink Tokens (Light & Dark)

| Token | Light Mode | Dark Mode | Usage |
| :--- | :--- | :--- | :--- |
| `--bg-canvas` | `#FFFFFF` | `#111317` | Main calendar time grid & month surface |
| `--bg-surface` | `#F7F8FA` | `#171A20` | Left & right sidebars, top toolbar |
| `--bg-elevated` | `#FFFFFF` | `#1E222A` | Modals, Command Palette, Menu-Bar Popover, Join Banner |
| `--bg-hover` | `#EEF0F4` | `#262B35` | Hover states on list rows, toolbar buttons |
| `--bg-active` | `#E4E8F0` | `#2F3643` | Selected navigation / active filter states |
| `--border-hairline` | `#E6E8EE` | `#262A33` | Time grid hour lines, panel dividers |
| `--border-subtle` | `#D5D9E2` | `#343A46` | Input borders, cards, buttons |
| `--ink-primary` | `#14171F` | `#F2F4F8` | Primary headings, event titles, active dates |
| `--ink-secondary` | `#525A6B` | `#9CA4B5` | Timestamps, secondary metadata, inactive tabs |
| `--ink-muted` | `#7A8294` | `#6E7789` | Hour gutter labels, disabled hints, past-day numbers |
| `--accent-primary` | `#2563EB` | `#5B8DEF` | Focus rings, Today pill, primary CTA, active selection |
| `--accent-now` | `#E5484D` | `#FF6369` | Current-time horizontal needle & dot |
| `--status-success` | `#15803D` | `#3DD68C` | Synced / connected / accepted indicator |
| `--status-warn` | `#B45309` | `#F5A623` | Offline pill, sync conflict, alert chips |
| `--status-danger` | `#DC2626` | `#F87171` | Validation error, auth revoked, destructive actions |

### 2.2 Color-Blind-Safe Calendar Palette (Okabe-Ito Inspired)

Every calendar color defines **3 paired tokens** (`bar`, `tint`, `ink`) guaranteeing **≥ 4.5:1 WCAG AA text contrast** in both Light and Dark modes:

| Palette Name | Bar (`3px` left accent) | Light Tint / Ink | Dark Tint / Ink | Safe Distinction |
| :--- | :--- | :--- | :--- | :--- |
| **Cobalt** (Work) | `#2563EB` | `#EFF6FF` / `#1E3A8A` | `rgba(59,130,246,0.20)` / `#BFDBFE` | Primary blue |
| **Vermilion** (Urgent / Calls) | `#D94E28` | `#FFF2ED` / `#7C2D12` | `rgba(234,88,12,0.22)` / `#FED7AA` | Red-orange (distinct from teal/blue) |
| **Teal** (Personal) | `#0D9488` | `#F0FDFA` / `#134E4A` | `rgba(20,184,166,0.20)` / `#99F6E4` | Cool green-blue |
| **Amber** (Focus / Deep Work) | `#CA8A04` | `#FEFCE8` / `#713F12` | `rgba(234,179,8,0.20)` / `#FEF08A` | High-luminance gold |
| **Plum** (Side Project) | `#9333EA` | `#FAF5FF` / `#581C87` | `rgba(168,85,247,0.22)` / `#E9D5FF` | Distinct purple |
| **Rose** (Family / Health) | `#DB2777` | `#FDF2F8` / `#831843` | `rgba(236,72,153,0.22)` / `#FBCFE8` | Distinct magenta |
| **Slate** (Mirrored Busy / ICS) | `#64748B` | `#F1F5F9` / `#334155` | `rgba(148,163,184,0.18)` / `#CBD5E1` | Neutral hatched pattern for mirrored blocks |

### 2.3 Typography Scale
- **Font Family:** Native system UI stack for instant load & OS familiarity: `-apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI Variable", "Segoe UI", Inter, sans-serif`.
- **Monospace (shortcuts, TZ offsets, markdown code):** `"SF Mono", "Cascadia Code", ui-monospace, monospace`.
- **Tabular Numerals:** `font-variant-numeric: tabular-nums` enforced on all time gutters, countdown timers, mini-month grids, and durations.

| Role | Size / Line-Height | Weight | Tracking |
| :--- | :--- | :---: | :--- |
| `text-title-lg` (Month header) | `18px / 24px` | `600` | `-0.02em` |
| `text-title-sm` (Panel / Modal title) | `14px / 20px` | `600` | `-0.01em` |
| `text-body` (Inputs, inspector, notes) | `13px / 18px` | `400` | `0` |
| `text-event-title` (Grid event chip) | `12px / 16px` | `600` | `-0.005em` |
| `text-event-meta` (Time, location, video) | `11px / 14px` | `500` | `0` |
| `text-micro` (TZ gutter, KBD badges, status) | `10.5px / 14px` | `500` | `+0.02em` |

### 2.4 Spacing, Radius, Elevation & Motion
- **Spacing Scale (`4px` base):** `2, 4, 8, 12, 16, 20, 24, 32 px`.
- **Radius:** `4px` (event chip, kbd tag), `6px` (buttons, inputs, small badges), `10px` (cards, popovers), `14px` (Command Palette, modals).
- **Elevation:**
  - `--shadow-sm`: `0 1px 2px rgba(0,0,0,0.06)` (buttons, segmented control)
  - `--shadow-md`: `0 8px 24px rgba(0,0,0,0.12), 0 0 0 1px var(--border-subtle)` (popovers, Join Banner)
  - `--shadow-lg`: `0 20px 50px rgba(0,0,0,0.22), 0 0 0 1px var(--border-subtle)` (Command Palette, Settings modal)
- **Motion:**
  - Micro-interaction (hover/press/chip appear): `120ms cubic-bezier(0.2, 0, 0, 1)`
  - Overlay enter/exit (Palette, Drawer, Banner): `180ms cubic-bezier(0.16, 1, 0.3, 1)`
  - Reduced motion (`@media (prefers-reduced-motion: reduce)`): all durations forced to `0.01ms`.

---

## 3. Density Modes

| Property | Comfortable (Default) | Compact (Power User) |
| :--- | :---: | :---: |
| Hour row height | `56px` | `40px` |
| Event chip padding | `4px 7px` | `2px 5px` |
| Event title size | `12px` | `11.5px` |
| Sidebar row height | `30px` | `24px` |
| Agenda row padding | `10px 14px` | `6px 12px` |
| All-day pill height | `22px` | `18px` |

---

## 4. Core Component Specifications

1. **Event Chip:** `3px` solid left bar, subtle tinted background, `4px` radius, crisp 1-line or 2-line title, optional video-camera icon badge (`Zoom`/`Meet`/`Teams`), diagonal subtle hatching for `Mirrored Busy` or `Tentative` blocks, `50%` opacity + strikethrough for `Declined` events, bottom `4px` drag-resize handle on hover.
2. **Time Grid & Multi-TZ Gutter:** Sticky header with weekday, date pill (solid Cobalt circle for Today), Open-Meteo weather icon + temp, collapsible All-Day strip, up to **3 pinned TZ columns** (`IST`, `PST`, `GMT`) left of the vertical grid, full-width `1.5px` red current-time needle with left anchor dot.
3. **All-Day Row:** Collapses cleanly at > 3 simultaneous all-day events with `"+2 more"` toggle; clearly separates multi-day spans from timed events.
4. **Mini-Month:** 7-column tabular calendar in Left Rail with active week range highlight band, subtle event indicator dots, and instant keyboard/click jump.
5. **Agenda Row:** Grouped by date sticky headers; left column shows aligned start–end time (`tabular-nums`), vertical color bar, title, video join button (on hover or when active), location, and notes indicator.
6. **NLP Quick-Entry Bar:** Persistent collapsible top strip (or floating modal via global hotkey). Single-line text input + live structured token chip bar beneath (`📅`, `🕒`, `🔁`, `📹`, `📁`, `🔔`, `📍`) where every chip is clickable to edit or dismiss.
7. **Command Palette (`Cmd/Ctrl+K`):** Centered `580px` floating dialog with fuzzy command & live FTS5 event search, grouped sections (`Actions`, `Calendar Sets`, `Jump to Date`, `Time Zone Converter`, `Events`), inline shortcut badges, and keyboard-only selection.
8. **Menu-Bar / System-Tray Popover:** Compact `320px × 440px` surface showing live countdown hero card for the next meeting with 1-click `Join` button, quick NLP add box, and today's scrollable remaining agenda.
9. **Join-Call Banner:** Floating `340px` card anchored top-right (non-focus-stealing), displaying meeting title, provider icon, live countdown (`Starts in 1m`), primary `Join Now` button (`⌘⇧J`), and quick `Notes` / `Dismiss` controls.
10. **Settings Panes & Provider Cards:** Clean two-column Settings dialog (`Accounts`, `Calendar Sets`, `Busy Mirroring`, `Tasks`, `Time Zones`, `BYO-AI`, `Appearance & Shortcuts`). Each provider card shows connection status, last incremental sync time, account email, BYO-OAuth toggle, and 1-click `Sync Now` / `Disconnect`.

---

## 5. Self-Critique Audit (Nielsen's 10 Usability Heuristics)

Run against our design specification and interactive [`prototype/index.html`](../prototype/index.html) before locking Phase 3:

| # | Heuristic | Issue Found in Initial Draft | Fix Applied in Design System & Prototype |
| :--- | :--- | :--- | :--- |
| 1 | **Visibility of system status** | Offline / busy-mirroring staleness wasn't immediately clear without opening Settings. | Added persistent top-right **Sync & Mirror Status Pill** showing `"Synced · Mirrored 4m ago"` (or amber `"Offline · 2 queued"`), clickable for live details. |
| 2 | **Match between system & real world** | Timezone columns only showed UTC offsets (`+5:30`, `-8`), which confuse users during DST transitions. | Display human-readable city/zone codes (`IST · BLR`, `PST · SF`, `GMT · LON`) in TZ gutter headers with automatic DST indicator. |
| 3 | **User control & freedom** | Dragging a recurring event or dismissing a parsed NLP chip lacked an obvious escape hatch. | Added `Esc` to cancel any drag/propose/modal, clickable `×` on every NLP token chip to fold false positives back into the title, and instant Undo (`Cmd/Ctrl+Z`). |
| 4 | **Consistency & standards** | Mixing macOS `⌘` glyphs on Windows builds alienates Windows users. | Parameterized shortcut badges via platform token (`⌘` on macOS, `Ctrl` on Windows) across all tooltips, palette rows, and cheat sheet. |
| 5 | **Error prevention** | Easy to accidentally double-book when proposing times or dragging tasks. | Propose-Times mode keeps all existing events across *all* accounts shaded on the grid; task drag-drop highlights overlapping meetings with a warm amber conflict border. |
| 6 | **Recognition rather than recall** | Users forget NLP tokens like `/Calendar` or `remind 10m`. | NLP input placeholder shows a live example, and typing `/` or `remind` opens inline autocomplete suggestions; `?` opens full shortcut cheat sheet. |
| 7 | **Flexibility & efficiency of use** | Switching between 5-day workweek and 7-day full week or changing density required diving into Settings. | Exposed `3d / 5d / 7d` directly in Week toolbar and density/theme toggles in both `Cmd/Ctrl+K` and top bar. |
| 8 | **Aesthetic & minimalist design** | Putting weather, multi-TZ, calendar sets, and task rail all open simultaneously cramped 1280px laptops. | Made both Left Rail (`[`) and Right Rail (`]`) independently collapsible with compact responsive breakpoints and calm hairline contrast. |
| 9 | **Help users recognize, diagnose & recover from errors** | Generic `"Sync failed"` toast gives power users no recovery path. | Provider cards and sync popover surface exact actionable cause (e.g., `"Token expired — Reconnect"`, `"Google 429 — retrying in 16s"`, `"M365 tenant requires IT approval — Copy request"`). |
| 10 | **Help & documentation** | New users unfamiliar with local-first or iCloud app-specific passwords might drop off during onboarding. | Added inline 3-step iCloud App-Specific Password guide (with direct `account.apple.com` link) and interactive Onboarding sample tasks (`"Drag me onto the grid"`). |

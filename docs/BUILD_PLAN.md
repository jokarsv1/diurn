# Phase 5: v1.0 Build Plan & Milestones (`docs/BUILD_PLAN.md`)

**Target:** Shippable, tested **v1.0 for macOS & Windows** (MIT Open-Source Core)  
**Working Name:** Diurn  
**Last Updated:** 2026-12-15

---

## Milestone Roadmap (3–5 Day Vertical Slices)

Each milestone follows the **Definition of Done** in [`AGENTS.md`](../AGENTS.md): acceptance criteria verified, automated tests passing, zero lint/type errors, docs & `DECISIONS.md` updated, and accessibility/keyboard checks passed.

| Milestone | Scope | Demoable Outcome | Key Acceptance Tests |
| :--- | :--- | :--- | :--- |
| **M1: Core Data, Time & Recurrence Engine** | Rust workspace (`crates/diurn-core`), SQLite/WAL + FTS5 schema & migrations, `jiff` TZDB + `rrule` RFC 5545 expansion, `"this and following"` split, video-link detector (50+ services). | Headless Rust core creates, queries, searches (FTS5), and expands recurring/DST/floating/all-day events accurately. | Unit + property-based DST/RRULE tests + 100k-event benchmark (`search < 50ms`, `range query < 10ms`). |
| **M2: Offline NLP Engine + 500-Phrase Golden Suite & BYO-AI Layer** | Deterministic offline NL parser (`ParsedIntent` + byte spans + ambiguity alternatives + Indian English idioms), versioned `prompts/nl_fallback_v1.toml`, BYO-AI provider trait (Ollama/LM Studio/OpenAI/Anthropic/Gemini/OpenRouter). | Live parsing of complex English/Indian English event & task sentences in < 5 ms with zero AI. | **500+ phrase golden dataset test suite achieving ≥ 95% pass rate.** |
| **M3: Multi-Provider Sync Engine, Outbox, Conflict Resolver & Mirroring** | `CalendarProvider` trait; Top 3 adapters (**Google Calendar REST v3** w/ `syncToken` + BYO OAuth, **Microsoft Graph** w/ `calendarView/delta` + infinite-loop circuit breaker, **iCloud / CalDAV** RFC 4791/6578) + read-only ICS; offline outbox; 3-way field merge & conflict parking; private Busy Mirroring engine. | Fault-injected 2-device concurrent offline sync & busy mirroring proven with zero data loss or duplication. | Mock-provider fault-injection CI suite (drops, 410, 412, 429, Graph loop, 2-device edits, mirroring loop guard). |
| **M4: Tauri 2 Desktop Shell & Core Views (macOS + Windows)** | Tauri 2 app (`src-tauri`), OS Keychain wrapper, tray/menu-bar countdown + popover, typed IPC commands, React 19 + TypeScript UI with Phase 3 Design System tokens (Light/Dark, Comfortable/Compact), Day / Week (3/5/7d) / Month / Agenda views, multi-TZ gutter, Open-Meteo weather. | Native desktop app launches fast on macOS & Windows with full offline CRUD across all 4 calendar views. | TypeScript strict check, Vitest component tests, keyboard navigation checks. |
| **M5: NLP Quick-Entry Bar, Cmd/Ctrl+K Palette, Tasks, Notes & Propose Times** | Live highlighted NLP bar with clickable dismissible token chips, `Cmd/Ctrl+K` Command Palette (actions + FTS5 search + TZ converter), Calendar Sets (`Mod+Shift+1..9`), Task Rail (Local + Google Tasks + Todoist + drag-and-drop time-blocking), Local Markdown Event Notes, Zero-Server Propose Times, Join-Call floating banner, Settings & Onboarding (< 2 min). | Complete end-to-end daily-driver workflows (J1–J7 from PRD) working smoothly via keyboard or mouse. | Integration tests for NLP→DB→View, drag-drop time-blocking, Propose Times clipboard output, and WCAG 2.2 AA audit. |
| **M6: Polish, CI/CD, Performance Verification & Release Prep** | Full 100k-event benchmark verification, GitHub Actions CI matrix (macOS + Windows + Linux core), `CHANGELOG.md`, docs sync (`AGENTS.md`, `DECISIONS.md`, `PRD.md`). | Green CI across Rust + TypeScript + benchmarks, ready for macOS & Windows packaging/signing. | All Rust + TS + Golden NLP + Sync Harness + 100k Perf tests passing with 0 warnings. |

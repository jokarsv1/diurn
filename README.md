# Diurn

**Local-first, open-source, keyboard-first calendar app for Mac.** (Windows is planned after v1.)

Diurn is a fast, privacy-first alternative to Fantastical, Notion Calendar, BusyCal, and Morgen — built with a **Rust core** (`diurn-core`), **Tauri 2 desktop shell**, and **React 19 + TypeScript** UI.

## Core Principles

- **Local-First & Offline-Ready:** All events, tasks, and meeting notes live in a local SQLite database (with optional SQLCipher encryption at rest and FTS5 instant search). Every core feature works 100% offline.
- **Zero-Server Architecture:** No hosted database, no Diurn user accounts, and zero telemetry by default. OAuth tokens and API keys are stored exclusively in macOS Keychain / Windows Credential Manager.
- **Top 3 Calendar Providers (Priority v1):**
  1. **Google Calendar** (REST v3 incremental `syncToken`, supports BYO Google Cloud OAuth Client ID)
  2. **Microsoft 365 / Outlook / Exchange** (Microsoft Graph v1.0 `delta` + `ImmutableId`, zero legacy EWS)
  3. **Apple iCloud & Generic CalDAV** (RFC 4791 / 6578 `sync-collection` + ETag), plus read-only ICS feeds
- **100% Offline Natural-Language Entry:** Instant (`< 1 ms`) deterministic parser supporting US, UK, and Indian English idioms (`tmrw`, `day after tomorrow`, `half past 4`, `DD/MM`), recurrences, alerts, video links, `/Calendar`, and `todo:` tasks — with zero AI required.
- **Bring Your Own AI (BYO-AI):** Disabled by default. Optionally connect Ollama, LM Studio, or your own OpenAI / Anthropic / Gemini / OpenRouter key.
- **Private Cross-Account Busy Mirroring:** Automatically blocks `"Personal — Busy"` on work calendars without leaking personal titles, with built-in loop prevention.
- **MIT Licensed Core:** All core dependencies are MIT / Apache-2.0 / ISC (zero copyleft dependencies).

## Verified Quality & Performance Budgets

| Metric | Target | Measured (`v0.1.0`) |
| :--- | :--- | :--- |
| Golden NLP Accuracy (520 phrases incl. Indian English) | `>= 95%` | **100.00% (520/520)** |
| Offline NLP Parse Latency | `< 5 ms` | **0.494 ms/phrase** |
| 100,000-Event (10-Year) 7-Day Range Query | `< 50 ms` | **34.68 ms** (debug build) |
| 100,000-Event FTS5 Full-Text Search | `< 16–50 ms` | **0.76 ms** |
| 2-Device Offline Sync + 410/429 Fault Injection | `0` lost / duplicated | **4/4 suites passed** |
| DST Gaps/Folds, Floating & RFC 5545 Recurrence | Deterministic | **6/6 suites passed** |

## Repository Structure

```text
/
├── AGENTS.md                   # Project principles, conventions & Definition of Done
├── CHANGELOG.md                # Release changelog
├── LICENSE                     # MIT License
├── Cargo.toml                  # Rust workspace manifest
├── package.json                # React 19 + TypeScript + Vite + Vitest frontend
├── prompts/
│   └── nl_fallback_v1.toml     # Versioned optional BYO-AI prompt
├── crates/diurn-core/          # Pure Rust engine (SQLite/FTS5, jiff/rrule, NLP, Sync, BYO-AI, Tasks, Weather)
│   └── tests/                  # golden_nlp (520), recurrence_props, sync_harness, perf_100k
├── src-tauri/                  # Tauri 2 shell (macOS DMG/App & Windows NSIS/MSI, Keychain, Menu Bar/Tray)
├── src/                        # React 19 + TypeScript UI (Day/Week/Month/Agenda, Cmd+K, NLP bar, Settings)
├── prototype/index.html        # Clickable static HTML/CSS/JS design prototype
└── docs/                       # Phases 0–5 specs (RESEARCH, PRD, UX, DESIGN_SYSTEM, ARCHITECTURE, BUILD_PLAN, ADRs)
```

## Quick Start

### Prerequisites
- **Rust** (stable) + Cargo
- **Node.js 22+** & **pnpm**
- For desktop packaging (`tauri build`): macOS Xcode Command Line Tools (macOS) or Visual Studio C++ Build Tools + WebView2 (Windows)

### Run Tests & Build Locally

```bash
# 1. Verify Rust core (unit, 520-phrase NLP, DST/RRULE property tests, sync fault harness, 100k perf)
cargo test --workspace -- --nocapture
cargo clippy --workspace --all-targets -- -D warnings

# 2. Verify React 19 + TypeScript frontend
pnpm install
pnpm typecheck
pnpm test
pnpm build

# 3. Run or package Tauri 2 desktop app (on macOS or Windows)
pnpm tauri:dev
pnpm tauri:build
```

## Documentation

- [Research & Market Analysis](docs/RESEARCH.md)
- [Product Requirements (PRD)](docs/PRD.md)
- [UX Specification & Keyboard Map](docs/UX.md)
- [Design System & Accessibility](docs/DESIGN_SYSTEM.md)
- [Technical Architecture](docs/ARCHITECTURE.md) & [ADRs](docs/adr/)
- [Build Plan](docs/BUILD_PLAN.md) & [Decision Log](docs/DECISIONS.md)

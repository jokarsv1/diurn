# ADR-001: App Shell & Platform Strategy — Tauri 2 (Rust Core + TypeScript UI)

- **Status:** Accepted
- **Date:** 2026-12-15
- **Deciders:** Founder & Founding Engineer

## Context
We must ship a fast, native-feeling, local-first desktop calendar for **both macOS and Windows in v1 (6–8 weeks, 1 builder + AI agents)**, with Linux in v1.1 and iOS/Android in v2, while meeting strict performance budgets (< 1s cold start, < 150 MB idle RAM, 60/120 fps).

## Options Evaluated (Scored 1–5)

| Criterion | **Tauri 2 (Rust + TS)** | **Electron (Node + TS)** | **Native Swift + Kotlin/WinUI** | **Flutter** |
| :--- | :---: | :---: | :---: | :---: |
| Native feel & OS chrome | 4 | 3 | **5** | 3 |
| Performance & idle RAM (< 150 MB) | **5** (~40–90 MB) | 2 (~250–500 MB) | **5** | 4 |
| OS integrations (Menu Bar, Tray, Keychain, EventKit) | **4.5** (Rust + thin Swift plugin) | 3.5 | **5** | 3 |
| Cross-platform reach (macOS + Win + Linux + Mobile) | **5** | 3 (no mobile) | 1 (3 separate codebases) | **5** |
| Solo + AI shipping speed for macOS + Win v1 | **5** | **5** | 2 | 3.5 |
| **Total (out of 25)** | **23.5** | 16.5 | 18.0 | 18.5 |

## Decision
Use **Tauri 2** with a pure **Rust domain core (`crates/diurn-core`)** and a **React 19 + TypeScript UI**, supplemented by a thin **native Swift bridge on macOS** for Apple EventKit (zero-password iCloud + Apple Reminders) and native menu-bar polish.

## Trade-offs & Mitigations
- *WebView variance (WKWebView on macOS vs WebView2 on Windows):* Mitigated via standard CSS Grid/Flexbox + system fonts + automated Playwright/CI checks on both OSes.
- *Apple Watch / Widgets / Siri App Intents (v2):* Will be built as thin native Swift extensions reading the shared encrypted container / IPC bridge, without duplicating the sync or recurrence engine.

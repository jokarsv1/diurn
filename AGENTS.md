# AGENTS.md — Project Context & Working Agreement

> Read this file at the start of every session. Keep it updated whenever architecture, repo layout, conventions, or phase gates change. When docs and code disagree, fix the docs or ask the founder—never let them drift.

## 1. Product Mission

Build a category-defining, **local-first, open-source calendar application** (a cross-platform alternative to Fantastical, Notion Calendar, Morgen, and BusyCal) engineered with the rigour of a top product team.

- **Product Name:** **Diurn** *(working name selected from Phase 0 shortlist; awaiting final trademark/domain lock from founder)*
- **Current Stage:** **v0.1.0 Core & Desktop Shell Built (Phases 0–5 + M1–M6 Core Complete)** — macOS & Windows Tauri 2 architecture ready; Rust core (`diurn-core`) and React 19 UI verified in CI-ready test suites.

## 2. Non-Negotiable Principles

1. **Local-first.** All calendar data lives on the user's device in an encrypted local database. The app is fully usable offline; sync runs opportunistically when a network is available.
2. **Near-zero server cost to the founder.** No hosted database, no user accounts on founder infrastructure, and no storage of user content on founder servers. Any feature that appears to require a server must be redesigned around zero-server / BYO-infra patterns or explicitly flagged.
3. **Bring your own AI (BYO-AI).** Every AI feature runs through a provider abstraction supporting local models (Ollama, LM Studio, any OpenAI-compatible endpoint) or the user's own API key (OpenAI, Anthropic, Gemini, OpenRouter). **Core features—including natural-language entry—must work 100% offline with no AI at all.**
4. **Bring your own keys (BYO-keys) for paid external data.** Paid third-party APIs (maps, flight status, etc.) require user-supplied keys or fall back to free, open data sources (e.g., Open-Meteo for weather).
5. **Open source (MIT core).** Prefer MIT or Apache-2.0 dependencies. **Flag any copyleft dependency (GPL, LGPL, AGPL, MPL, etc.) to the founder before adding it.**
6. **Privacy by default.** Zero telemetry unless the user explicitly opts in. All OAuth tokens, passwords, and API keys are stored exclusively in the OS keychain.
7. **Keyboard-first and fast.** Every action is reachable from the keyboard. Native feel with 60/120 fps interactions and strict performance budgets.
8. **Original identity.** Never copy Fantastical's or any competitor's name, branding, icons, or exact layouts. Learn from the category, then design our own.

## 3. Workflow, Phases & Gates

Work strictly in phases. Each phase writes deliverables to `/docs`. At the end of each phase, stop, summarise decisions and open uncertainties, and wait for founder approval (unless instructed to `"continue autonomously"`, in which case log every decision in `docs/DECISIONS.md`).

| Phase | Deliverable(s) | Status |
| :--- | :--- | :--- |
| Pre-Phase 0 | `AGENTS.md`, `docs/DECISIONS.md` | Done |
| Phase 0: Research | `docs/RESEARCH.md` | Done |
| Phase 1: Product Definition | `docs/PRD.md` | Done |
| Phase 2: UX Design | `docs/UX.md` | Done |
| Phase 3: UI & Design System | `docs/DESIGN_SYSTEM.md`, `prototype/index.html` | Done |
| Phase 4: Technical Architecture | `docs/ARCHITECTURE.md`, `docs/adr/ADR-001..005` | Done |
| Phase 5: Build Plan & v0.1 Build | `docs/BUILD_PLAN.md`, `crates/diurn-core`, `src-tauri`, `src`, `.github/workflows/ci.yml` | Done (v0.1.0 verified) |

### Escalation Rules (Always Ask Before Proceeding)
Ask the founder before irreversible or costly decisions:
- Licence terms / dual-licensing changes
- Final product name, trademark, or domain selection
- Paid services or infrastructure commitments
- OAuth app registration (Google Cloud, Microsoft Entra, etc.)
- Data-model / schema breaking changes once v1 development starts
- Adding any copyleft dependency

## 4. Repository Layout

```text
/
├── AGENTS.md                   # Agent context & rules (this file)
├── CHANGELOG.md                # Release changelog
├── LICENSE                     # MIT License
├── README.md                   # Quickstart, verified budgets & architecture overview
├── Cargo.toml                  # Rust workspace (`crates/diurn-core`; `src-tauri` built on desktop hosts/CI)
├── package.json                # React 19 + TypeScript + Vite + Vitest frontend
├── pnpm-workspace.yaml         # pnpm v12 build script policy
├── .github/workflows/          # ci.yml (core/UI/Tauri), pages.yml (website), release.yml (macOS/Win)
├── prompts/
│   └── nl_fallback_v1.toml     # Versioned optional BYO-AI prompt (v1.0.0)
├── crates/diurn-core/          # Pure Rust core (SQLite/FTS5/SQLCipher, jiff/rrule, NLP, Sync, Migration, Guardrails, Travel, BYO-AI, Tasks, Weather)
│   ├── src/                    # db, time, nlp, sync, migration, guardrails, travel, ai, tasks, video, weather, models
│   └── tests/                  # golden_nlp (520), recurrence_props, sync_harness, perf_100k, qa_edge_cases, migration_guardrails_travel
├── src-tauri/                  # Tauri 2 desktop shell (macOS DMG/App, Windows NSIS/MSI, Keychain, Menu Bar/Tray)
├── src/                        # React 19 + TypeScript UI (Gen-Z design system, Onboarding, Import/Switch, Guardrails, Travel Parser)
├── website/                    # Scroll-animated GitHub Pages product & download website
├── prototype/                  # Phase 3: Static clickable HTML/CSS/JS prototype
└── docs/
    ├── DECISIONS.md            # Running decision log across phases
    ├── RESEARCH.md             # Phase 0: Market, user pain, OSS, API constraints
    ├── PRD.md                  # Phase 1: Personas, journeys, MoSCoW scope, pricing
    ├── UX.md                   # Phase 2: IA, flows, screen states, shortcuts, a11y
    ├── DESIGN_SYSTEM.md        # Phase 3: Tokens, components, density, heuristics audit
    ├── ARCHITECTURE.md         # Phase 4: Stack, schema, sync, time, NLP, security, perf
    ├── BUILD_PLAN.md           # Phase 5: 3–5 day milestones with acceptance criteria
    └── adr/                    # ADR-001 through ADR-005
```

## 5. Coding & Engineering Conventions

- **Toolchains & Lints:** Rust (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`), TypeScript (`tsc --noEmit` strict mode, zero `any`, `vitest run`, `vite build`).
- **Think before coding:** Write or update the plan/ADR before non-trivial implementation.
- **Typed core:** Strict type checking everywhere; zero `any` / unchecked casts in core time, sync, and NLP modules.
- **No hand-rolled recurrence or timezone maths:** Use battle-tested IANA timezone (`jiff`) and RFC 5545 RRULE (`rrule`) libraries.
- **Sync correctness first:** Sync engine and mock-provider fault-injection harness are built and proven before UI views depend on them.
- **Versioned prompts:** Any optional BYO-AI prompts live in versioned repo files (`prompts/`), never hardcoded inline without version metadata.
- **Documentation integrity:** Preserve unrelated comments/docstrings; keep `docs/` in sync with implementation at every milestone.
- **Security hygiene:** Never log secrets, OAuth tokens, or PII (`SecretString` redacts `Debug`/`Display`); never commit credentials; pin/audit dependencies.

## 6. Quality Bar & Performance Budgets

- **Native feel:** Zero layout jank, instant optimistic updates, clear sync status indicators.
- **NLP accuracy:** ≥ 95% pass rate on a 500+ phrase golden dataset (including Indian English and edge cases) — currently **100.00% (520/520)** at **0.494 ms/phrase**.
- **Sync reliability:** Zero data-loss or duplication bugs in the sync test harness, including concurrent offline edits across two devices (`sync_harness`: 4/4 passing).
- **Performance (on 100,000 seeded events over 10 years, checked in CI):**
  - Cold start: `< 1 s`
  - View switching / 7-day range query: `< 50 ms` (verified: `34.68 ms` debug)
  - Full-text search (FTS5): `< 16–50 ms` (verified: `0.76 ms`)
  - Scrolling: smooth `60/120 fps`
  - Idle memory: `< 150 MB` RSS (per Phase 4 `docs/ARCHITECTURE.md`)
- **Accessibility:** WCAG 2.2 AA compliance, full keyboard navigation, screen-reader labels, reduced-motion support, colour-blind-safe palettes (Okabe-Ito).

## 7. Definition of Done (Every Milestone)

A milestone is **not done** until all of the following are complete:
1. Acceptance criteria met and demoed (short demo summary provided to founder).
2. Unit and integration tests written and passing in CI.
3. No new lint or type errors.
4. Docs updated: `docs/PRD.md` scope status, `docs/ARCHITECTURE.md` notes, `docs/DECISIONS.md`.
5. Accessibility and keyboard navigation checks completed for any new UI.
6. A short changelog entry added.

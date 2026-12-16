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

# ADR-003: Multi-Provider Sync Engine, Outbox & Conflict Resolution

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Sync bugs (lost events, duplicated recurrences, silent overwrites) are the #1 trust-killer in calendar apps. v1 must sync reliably with the Top 3 providers — **Google Calendar**, **Microsoft 365 / Outlook (Graph)**, and **Apple iCloud (CalDAV + EventKit)** — plus generic CalDAV and read-only ICS, with zero founder servers.

## Decision
1. **Single `CalendarProvider` async trait** in `crates/diurn-core/src/sync/`.
2. **Transactional Local Outbox:** Every local mutation updates `events` and inserts an outbox row with an `idempotency_key` and `base_etag` in one SQLite transaction.
3. **Incremental Sync First:** Google `syncToken` (with `410 Gone` full reset + BYO OAuth Client ID support for May 2026 quota caps), Microsoft Graph `calendarView/delta` (with `ImmutableId` + **page-fingerprint infinite-loop circuit breaker**), CalDAV RFC 6578 `sync-collection` + `ETag` (`If-Match`).
4. **3-Way Field-Level Merge + Visible Conflict Parking:** When remote `ETag` diverges, diff local vs base (`raw_provider_json`) vs remote. Non-overlapping field edits auto-merge; same-field conflicts park in `sync_conflicts` for explicit user resolution (`Keep Local / Keep Remote / Keep Both`). Never silently discard user edits.
5. **Fault-Injection Harness First:** Prove zero loss/duplication across simulated 2-device concurrent offline edits, network drops, HTTP 410/412/429 responses, and Graph pagination loops before shipping UI views.

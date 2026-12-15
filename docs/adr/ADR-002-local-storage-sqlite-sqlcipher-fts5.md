# ADR-002: Local Storage — SQLite / SQLCipher + FTS5

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
The app is strictly local-first, must store 100,000+ events over 10 years, support < 50 ms full-text search offline, encrypt data at rest, and guarantee atomic local writes + sync outbox queuing.

## Options Evaluated
1. **Plaintext `.ics` directory (like `rencal`/`caldir`):** Human-readable and scriptable, but fails encryption-at-rest, degrades badly on 100,000-file directory scans on Windows NTFS, and lacks transactional outbox/FTS5 search.
2. **Embedded KV store (`sled`/`redb`):** Fast, but requires hand-rolling range indexes, joins, and full-text search.
3. **SQLite (WAL) + SQLCipher (AES-256) + FTS5 (`rusqlite`):** Battle-tested, single-file ACID transactions, native FTS5 full-text search (< 10 ms on 100k rows), zero-server, MIT/BSD permissive licensing.

## Decision
Use **SQLite in WAL mode via `rusqlite`** (supporting `bundled-sqlcipher-vendored-openssl` for production AES-256 encryption at rest with the 256-bit key stored in the OS Keychain, and standard bundled SQLite for fast headless tests) plus **FTS5** triggers for instant search and a `.ics` export/backup command for portability.

# ADR-004: Time, IANA Time Zones & RFC 5545 Recurrence (`jiff` + `rrule`)

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Hand-rolled timezone/DST or recurrence logic inevitably corrupts schedules across DST transitions, travel, and "this and following" edits. Research also showed `rrule.js` is in maintenance mode and `ical.js` is MPL-2.0 (weak copyleft).

## Decision
- Use **`jiff`** (BurntSushi, v1.1+, MIT/Unlicense) for all IANA timezone, civil date, DST gap/overlap disambiguation, and CLDR Windows→IANA timezone mapping.
- Use **`rrule`** (`fmeringdal/rust-rrule`, MIT/Apache-2.0) for RFC 5545 `RRULE` / `RRuleSet` (`EXDATE`, `RDATE`) expansion, with strict iteration limits against malformed rules.
- Store timed events with `(UTC instant + IANA timezone ID)`, all-day events as pure civil dates (`YYYY-MM-DD`), and floating events with explicit `FLOATING` timezone marker.
- Enforce property-based tests (`proptest`) covering DST spring-forward gaps, fall-back folds, leap days (`Feb 29`), and `"this and following"` splits.

---
id: p-pn4q63tcf5
title: An event-store append failed once on a temp sweep in a questions head test (event store, priority low; seen 2026-11-19)
status: done
priority: P3
area: event-store
created: 2026-11-19
---

# Why

`apps/fgos/tests/questions_head.rs` `only_the_secretary_answers...` failed 1 of 4 runs with `event-store-append-failed ... NotFound (during sweep_temps of .../.git/fgos/events)`; not reproduced in 8 single runs and 48 parallel runs (main and branch).

# Done when

A cause named for the sweep race (or the test's temp layout) and a fix with a proof that two appends sweeping the same events dir never fail NotFound.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Second sighting 2026-11-29 16:06: it failed release c-1437100-1795942312362 (checks-failed, the only red of 6126 tests) in test/direct/fgos-edit.test.mjs:487, event-store-io NotFound during sweep_temps of the events dir. A flake that fails a release blocks every plan waiting on activation (261129-0800-confined-heads-locks live check, 261129-0800-landing-load-dirty-main).

## Closing note

Landed in 1c10f77b43, f579f10b8c; full release gate green at c5e16e68e8 (release check c-21916-1796300065412). Recorded by the supervisor on 2026-12-03.

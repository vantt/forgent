---
id: p-abdkr7uiew
title: "Bug: claimWork's event-log read-count regressed after Tầng A sharding —…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: claimWork's event-log read-count regressed after Tầng A sharding — test/runner/claim-port.test.mjs's 'reads event log 4 times per call' assertion now reads 6 (was 8 before tsk-3tp-1's fix, target is 4 per tsk-3jh dedupe + tsk-49e incremental snapshot). Pre-existing regression from the tsk-3ve multi-file event-log migration, outside claim-port.mjs's own footprint (no changes needed there for tsk-3tp-1/tsk-3ve). Documented with full detail in docs/history/tsk-3tp-1/iron-law-evidence.md. Needs investigation into why the sharded multi-file replay path causes 2 extra reads per claimWork call.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3tb
old status: todo
kind: bug
deps: none
refs: none

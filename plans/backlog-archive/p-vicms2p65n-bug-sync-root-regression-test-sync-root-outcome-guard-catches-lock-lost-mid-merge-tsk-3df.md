---
id: p-vicms2p65n
title: "bug: sync-root regression test \"sync-root outcome guard catches lock-lost-mid-merge (tsk-3df)\"…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

bug: sync-root regression test "sync-root outcome guard catches lock-lost-mid-merge (tsk-3df)" (test/cli/fgos-merge.test.mjs:1160-1201) is timing-flaky under concurrent load, causing spurious npm test failures unrelated to the item being verified. The test sets FGOS_HEARTBEAT_INTERVAL_MS=10 and busy-waits 50ms in a spawned verify subprocess (lockOverwriter) to simulate the main-checkout lock being overwritten mid-merge, then asserts sync-root's outcome is 'blocked'/'lock-lost-mid-merge', never 'synced'. This is a real wall-clock timing race, not a mock. Reproduced directly while implementing tsk-3cx: full npm test run failed this exact assertion (actual: 'synced', expected: not 'synced') while the machine had multiple concurrent fgOS sessions active; re-running the same test in isolation (node --test test/cli/fgos-merge.test.mjs --test-name-pattern lock-lost-mid-merge) passed 60/60; a subsequent full-suite rerun also passed clean (3813 pass/0 fail/5 skip). Confirmed not a duplicate: tsk-3df (delivered) is the item that added this test; tsk-12o (todo) tracks a different gap (missing coverage for the merge-failed-unclassified outcome); tsk-3tv (todo) tracks a different gap (discarded underlying git error) -- none of these track this test's own timing-sensitivity under load. This repo has fixed the same class of bug before (tsk-3ld, tsk-1u7, tsk-3wn, tsk-597 -- all test-flaky-under-high-load fixes), so this fits established precedent. Fix direction: widen the timing margins (raise the busy-wait window and/or heartbeat interval so the race window survives scheduler jitter under concurrent load) or make the fault injection deterministic (e.g. synchronize on a file/event instead of a fixed sleep) rather than relying on real wall-clock timing.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-29o
old status: todo
kind: bug
deps: none
refs: none

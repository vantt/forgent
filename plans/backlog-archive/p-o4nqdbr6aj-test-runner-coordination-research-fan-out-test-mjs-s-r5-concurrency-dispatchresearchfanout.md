---
id: p-o4nqdbr6aj
title: "test/runner/coordination-research-fan-out.test.mjs's 'R5 concurrency: dispatchResearchFanOut…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

test/runner/coordination-research-fan-out.test.mjs's 'R5 concurrency: dispatchResearchFanOut fanning out to 2 branches CONCURRENTLY, maxConcurrency:1' test flakes under full-suite load (observed 3x during test-suite-feedback-cost track, 2026-09-15/16) -- the assertion 'expected the rejected branch not to wait out the in-flight executor's delay' depends on a tight wall-clock timing window that full-suite CPU contention can miss. Always passes in isolation. Needs either a wider timing margin or a non-wall-clock-dependent assertion of the same invariant.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4rn
old status: todo
kind: bug
deps: none
refs: none

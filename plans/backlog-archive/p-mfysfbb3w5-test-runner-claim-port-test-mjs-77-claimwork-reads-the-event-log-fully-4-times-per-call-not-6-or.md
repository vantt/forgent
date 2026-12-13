---
id: p-mfysfbb3w5
title: test/runner/claim-port.test.mjs:77 'claimWork reads the event log fully 4 times per call, not 6 or…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

test/runner/claim-port.test.mjs:77 'claimWork reads the event log fully 4 times per call, not 6 or 7' now fails for real (actual 6, expected 4) -- stale since commit b727d9a7 'fix(state): route claim-port + CLI test helpers through multi-file event reads' (part of the sweep-checkpoint/events-sharding work) changed claimWork's real read count without updating this test's hardcoded expectation. Confirmed reproducible in isolation (node --test test/runner/claim-port.test.mjs), unrelated to any other in-flight work -- found while running the full test/cli+test/runner suite for an unrelated item (tsk-31v).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4cf
old status: todo
kind: bug
deps: none
refs: none

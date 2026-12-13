---
id: p-syhdye3gpr
title: test/runner/dispatch.test.mjs's 'the committed .fgos/config.json runner section declares the gather
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

test/runner/dispatch.test.mjs's 'the committed .fgos/config.json runner section declares the gather capacity' fails on main: AssertionError capacities.gather must exist. Caused by tsk-5tm-2 (delivered, 'Remove gather capacity, its tool-registry entry, and dead references') removing the gather capacity from .fgos/config.json's runner section without updating this test, which still asserts it exists with the old shape (for gather, needs prompt-completion, carries repo-content, kind cli, allowCrossProvider true). Confirmed pre-existing and unrelated to any other work via git stash against the base commit before the gateway-audit session's own changes -- reproduces identically. Fix direction: either the test is now stale and should be deleted/updated to match tsk-5tm-2's own intentional removal, or tsk-5tm's own in-flight capacity/executor redesign (parent, still todo/executing) is expected to restore an equivalent capacity later and the test should wait -- needs a real decision, not a guess.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2y4
old status: blocked
kind: bug
deps: none
refs: none

---
id: p-ogtqzelulu
title: rollbackReadOnlyMutations (src/runner/dispatch/assignment-runner.mjs) has zero callers…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

rollbackReadOnlyMutations (src/runner/dispatch/assignment-runner.mjs) has zero callers codebase-wide -- a read-only-graded dispatch that writes a real file gets correctly graded status:'failed'/confidence:'failed', but the file itself is never actually removed. Confirmed pre-existing (predates commit 86d0106c), found during group-thinking-plan-loop's P01.1 kernel-cell red-team review. Wire rollbackReadOnlyMutations into executeAssignment's real settlement path in assignment-runner.mjs so a failed read-only-violation run actually cleans up the file it wrote, matching what test/runner/coordination-mutation-unlock.test.mjs's own Tests First #5(a) originally (incorrectly) claimed was already verified.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2bu
old status: todo
kind: task
deps: none
refs: none

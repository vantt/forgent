---
id: p-6tgx6ognsx
title: "bug: sync-root.mjs's defensive guard (sync-root-unhandled-outcome, blocks reporting false 'synced'…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

bug: sync-root.mjs's defensive guard (sync-root-unhandled-outcome, blocks reporting false 'synced' when mergeRunnerItem returns an unrecognized outcome) has no regression test anywhere in the current test suite. tsk-1cp's own doc claims coverage at test/cli/fgos.test.mjs:6374, but that file does not exist in the current tree -- confirmed via test -f and grep -rl 'sync-root-unhandled-outcome' test/ (no hits anywhere). Likely stale citation from a later refactor that moved this code from bin/fgos.mjs into src/verbs/merge/sync-root.mjs (sync-root.mjs:147-167, if (result.outcome !== 'merged')) without updating the doc. Real gap: a guard that exists specifically to prevent sync-root from silently reporting success on a merge that never actually landed has zero test protection today. Found while implementing tsk-2qp (approve lock guards merge/commit); out of that item's own scope so not fixed there. Fix: add a regression test exercising sync-root's outcome-guard with an unrecognized mergeRunnerItem outcome (e.g. reuse the new lock-lost-mid-merge outcome tsk-2qp just added, or a synthetic unknown one) asserting sync-root reports an error/blocked result, never 'synced'; correct the stale doc citation in tsk-1cp's own explanation doc to point at the real current location.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3df
old status: blocked
kind: bug
deps: none
refs: none

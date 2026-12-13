---
id: p-nel35nx6zi
title: "bug: sync-root.mjs's defensive outcome guard (sync-root-unhandled-outcome,…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

bug: sync-root.mjs's defensive outcome guard (sync-root-unhandled-outcome, src/verbs/merge/sync-root.mjs:147-167) has no test coverage for the 'merge-failed-unclassified' outcome specifically through sync-root's own call path. Confirmed via grep: mergeRunnerItem can return 'merge-failed-unclassified' (src/runner/merge.mjs:1261,1270), it is tested at the mergeRunnerItem unit level (test/runner/merge.test.mjs:468,697), but no CLI-level test exercises sync-root's guard catching it (unlike 'merge-blocked-other-item', covered by test/cli/fgos-merge.test.mjs:1123, and 'lock-lost-mid-merge', covered by the new test tsk-3df just added at test/cli/fgos-merge.test.mjs:1160). Found while implementing tsk-3df (docs/history/tsk-3df-sync-root-guard-regression-gap/RESEARCH.md); out of that item's own scope so not fixed there. Fix: add a CLI-level regression test in test/cli/fgos-merge.test.mjs, reusing makeDriftedRoot's verify-injection technique (test/cli/helpers/fgos-cli-harness.mjs:605), that forces mergeRunnerItem to return 'merge-failed-unclassified' for a sync-root call and asserts sync-root reports outcome 'blocked' with reason 'merge-failed-unclassified' and a frictions entry with errorClass 'sync-root-unhandled-outcome' -- never 'synced'.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-12o
old status: blocked
kind: bug
deps: none
refs: none

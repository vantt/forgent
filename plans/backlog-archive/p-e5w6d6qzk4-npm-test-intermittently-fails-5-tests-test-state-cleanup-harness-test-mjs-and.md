---
id: p-e5w6d6qzk4
title: npm test intermittently fails 5 tests (test/state/cleanup-harness.test.mjs and…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

npm test intermittently fails 5 tests (test/state/cleanup-harness.test.mjs and test/cli/fgos-read.test.mjs: checkMergeStillResolves/checkRetrospectiveContent/checkCleanupTTLElapsed cases) when run as part of the full suite, but the same 2 files pass 151/151 clean when rerun in isolation immediately after. Hit live during tsk-2tmk's own fgos return (first attempt failed with these 5 tests red, exitStatus 1; isolated rerun of the exact same 2 files passed 100%; retrying fgos return on the same commit then passed clean). Root cause not yet diagnosed -- suspect contention from the many real git branches these tests create/switch as fixtures (dozens of Switched-to-a-new-branch lines visible in the full-suite output) possibly racing under load or against other concurrent sessions on the shared main checkout. This flakiness undermines the repo's proof-not-assertion verify discipline since npm test gates nearly every item's own verify command.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2rn
old status: todo
kind: feature
deps: none
refs: none

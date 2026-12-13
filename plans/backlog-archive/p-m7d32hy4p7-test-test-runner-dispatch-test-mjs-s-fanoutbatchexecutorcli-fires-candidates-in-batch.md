---
id: p-m7d32hy4p7
title: Test test/runner/dispatch.test.mjs's "fanoutBatchExecutorCli fires candidates in batch…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Test test/runner/dispatch.test.mjs's "fanoutBatchExecutorCli fires candidates in batch concurrently with overlapping execution windows" is flaky under real node --test concurrency, unrelated to any recent diff. Failed identically 4 times in one session (2026-08-26): once during tsk-1sl's own npm test verify (docs/history/tsk-1sl/iron-law-evidence.md), twice during tsk-gli's npm test verify retries (docs/history/work-state-explanation-d20-claims-sync/plan.md), and once in a standalone full-suite run with zero other competing processes. Same assertion every time: Expected execution windows to overlap, with candidate 1 and candidate 2's timestamp windows separated by a few hundred ms instead of overlapping. The test passed cleanly every time it was run in isolation (node --test --test-name-pattern on just this test), twice confirmed. This points to the assertion's timing margin being too tight under the real concurrency load node --test's own full-suite run creates (many tests spawning real child processes simultaneously), not a regression in any of the diffs that happened to trip it. Needs: either a wider timing tolerance in the test's own overlap assertion, or a more deterministic way to prove concurrent dispatch (e.g. synchronization points/mocked timers) instead of relying on real wall-clock windows under full-suite load.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5o1
old status: todo
kind: bug
deps: none
refs: none

---
id: ds-bw6yf7nyob
title: "Discovery: Full-gate tests fail only under parallel host load (questions_head lock timeout, run-tests real-run, canary)"
status: settled
source:
  - p-lkankv25yz
created: 2026-12-24
case: wf-run-1798083571951-31f1e320
---

# Discovery: Full-gate tests fail only under parallel host load (questions_head lock timeout, run-tests real-run, canary)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Plan 261208-1033 already worked most of this row and is closed, with the row left open. Its questions_head case passed 20/20 under load and two full release checks were green, which is short of the row's 10 consecutive full-gate runs; no cause is recorded for the questions_head failure. The driver-loop scout test no longer exists (deleted with the loop by 6943966d04). The fgctl activation-gate test now accepts the unreadable-process refusal. Remaining work: run the surviving named tests in 10 consecutive full-gate runs under concurrent-land load, and name and fix the cause of any that fails.

## 4. Quyết định đã chốt

**D1**

> The driver-loop scout case is retired with its behaviour (commit 6943966d04, 'delete Work, port none'); record that in the row instead of measuring it.

**D2**

> The earlier 20/20 targeted runs and 2 green release checks are prior evidence, not completion of the row's Done-when; no cause for the questions_head failure is proven.

**D3**

> A full-gate run means the trunk suite (npm test and cargo test --workspace), not a release check: the closing gate now runs affected tests (AGENTS.md definition of done, D-ADR0086) and can reuse a recorded green result (commit ad3e207391).

**D4**

> A longer timeout or retry counts as a fix only with a measured cause (the row's Done-when; plan 261208-1033 non-goals).

## Hand-off

**Outcome (the item as written)**

> Full-gate tests fail only under parallel host load (questions_head lock timeout, run-tests real-run, canary)
> 
> 
> # Why
> 
> The tier-2 plan's release check went red 4 times on tests outside its footprint that pass alone: apps/fgos/tests/questions_head.rs:983 EventStoreLockTimeout (runs 3 and 4), test/scripts/run-test-canary.test.mjs:363 and run-tests.test.mjs real-run cases, a driver-loop scout test, fgctl git_wal_activation_gate.rs:349. Host load average was about 34 while other leads landed. A flaky full gate parks every plan's closing phase and blocks releases.
> 
> # Done when
> 
> Each named test either passes 10 consecutive full-gate runs at host load comparable to concurrent lands, or has a named cause and a fix (timeouts scaled to load or the shared resource isolated); evidence linked in this row.
> 
> # Notes
> 
> Evidence table: plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md (tickets c-3125902-1796286985696, c-3136100-1796289196459). Related: p-pn4q63tcf5 (event-store sweep NotFound in the same questions_head test).

**Verify command**

> for i in 1 2 3 4 5 6 7 8 9 10; do npm test && cargo test --workspace || exit 1; done

**Evidence**

> plans/backlog/p-lkankv25yz-full-gate-tests-fail-only-under-parallel-host-load-questions-head-lock-timeout-run-tests-real-run-canary.md:19 - Done when: 10 consecutive full-gate runs under load, or a named cause and fix, evidence linked in the row
> plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md:26 - original failures, runs 2 to 6
> plans/261208-1033-full-gate-green-under-load/reports/phase-03-load-causes.md:55 - questions_head 20/20 under load, no lock-busy failure, no change made
> plans/261208-1033-full-gate-green-under-load/reports/lead-261209-0620-closing-report.md:14 - driver-loop git-spawn-failed not reproduced, row stays open
> plans/261208-1033-full-gate-green-under-load/reports/lead-261209-0620-closing-report.md:22 - two consecutive green release checks c-72016 and c-75017
> apps/fgos/tests/questions_head.rs:983 - the test expects a lock-busy ticket while it holds the event-append lock
> packages/event-store/rust/src/locks.rs:16 - APPEND_WAIT_MS is 5000; Held or Timeout becomes EventStoreLockTimeout (lines 50-53)
> packages/run-supervisor/rust/src/head_request.rs:4803 - a route refusal coded event-store-lock-timeout is what turns this verb into the lock-busy wait
> apps/fgctl/tests/git_wal_activation_gate.rs:371 - a git-predecessor-writer-live refusal from a hidden process of the machine is accepted
> test/scripts/run-test-canary.test.mjs:349 - the real-spawn canary case still exists

Source: p-lkankv25yz

discussion: settled

---
id: ds-az7tezhtcj
title: "Discovery: The release gate at main 21d66ef2bb fails two tests: the v1 main-checkout.lock init test and the confined-run setsid cleanup test that p-vqwpkam4be marked fixed"
status: settled
source:
  - p-uwbky7tyr4
created: 2026-12-24
case: wf-run-1798090082916-caca6bbd
---

# Discovery: The release gate at main 21d66ef2bb fails two tests: the v1 main-checkout.lock init test and the confined-run setsid cleanup test that p-vqwpkam4be marked fixed

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No code change is needed; the row looks already satisfied and only needs closing through the normal plan door. (1) The v1 lock test failed because the activation gate's predecessor scan refused on a process whose argv could not be read, not because init read the v1 file. c6081fa263 (2026-12-22) judges such a process again and is in v0.2.0-rc.53. (2) mailbox-live-confined.test.mjs and its harness were deleted by 657a0d8d2a (2026-12-15), so that test no longer exists. (3) Release runs on 2026-12-24 ended released. No test was run in this read-only pass.

## 4. Quyết định đã chốt

**D1**

> Do not change code for the v1 lock init failure: the cause is handled by the repeat of the predecessor scan for an unreadable argv.

**D2**

> Do not restore or repair the deleted mailbox-live-confined test: its subject, the frozen Node harness, is gone.

**D3**

> Close the row on the recorded release outcomes. A row closes done only through a plan that cites it, so this takes a thin plan and no implementation.

## Hand-off

**Outcome (the item as written)**

> The release gate at main 21d66ef2bb fails two tests: the v1 main-checkout.lock init test and the confined-run setsid cleanup test that p-vqwpkam4be marked fixed
> 
> 
> # Why
> 
> Release ticket c-1424578-1796798065875 (2026-12-09) ended checks-failed after about 25 minutes of npm test. Failing: 'a leftover v1 .fgos/main-checkout.lock file is never read: init passes over it' and 'ending a confined run leaves no process, whether it ignores SIGTERM or forked a setsid child'. The second was closed as done by plan 261208-1033-full-gate-green-under-load, so it has come back. No release runs until the gate is green, and the active release already drifts from the checkout.
> 
> # Done when
> 
> Both tests pass in a release check on a loaded host (or are proved flaky and fixed at the cause), and the next fgos release run answers released.
> 
> # Notes
> 
> Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1424578-1796798065875.log. Supervision event 741c2c8150dd8d37. Related: p-vqwpkam4be.

**Verify command**

> node scripts/run-tests.mjs test/rust-host/fgctl-init.test.mjs && cargo test -p fgos-distribution a_scan_that_only_objects

**Evidence**

> .fgos/runtime/head-tickets/supervisor-forgent/c-1424578-1796798065875.log:22723 - the v1 lock test failed with git-predecessor-writer-live: process scan incomplete, pid 2674072 argv unreadable
> packages/distribution/rust/src/git_gate.rs:103 - 'argv unreadable' is one of the marks for which the scan is repeated (lines 105-131); c6081fa263 changed this file and is an ancestor of v0.2.0-rc.53
> test/rust-host/fgctl-init.test.mjs:131 - the leftover v1 file case is now part of the held-lock test (merged by 031c70fafb)
> .fgos/runtime/head-tickets/supervisor-forgent/c-1424578-1796798065875.log:25530 - the setsid test failed at test/scripts/mailbox-live-confined.test.mjs:311 with two pids left
> commit 657a0d8d2a - deletes test/scripts/mailbox-live-confined.test.mjs and scripts/lib/mailbox-live-confined.mjs; it names packages/execution/engine tests such as confinement_cleanup.rs as owners of the retired proofs
> .fgos/runtime/head-tickets/supervisor-forgent/c-1939679-1798076194630.json - release run started 2026-12-24T01:36Z ended released; c-3338451-1798071466330.json did too

Source: p-uwbky7tyr4

discussion: settled

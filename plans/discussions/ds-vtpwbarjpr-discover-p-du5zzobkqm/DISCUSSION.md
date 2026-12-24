---
id: ds-vtpwbarjpr
title: "Discovery: The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load"
status: paused
source:
  - p-du5zzobkqm
created: 2026-12-24
case: wf-run-1798090725533-ac208412
---

# Discovery: The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test the item asks to fix, and the Node land path under it, were deleted by 4b667b497c (2026-12-16), so its Done-when cannot be met as written.

**Open: the missing point**

> What the row should now be: retired as obsolete (recommended: the flaky test no longer exists and the Rust CAS-loss proof uses no sleep to order the race), or re-aimed at a new proof for the Rust land door's retry when the trunk moves before prepare. A text search found no test asserting the literal land-target-changed; whether another test proves that retry under a different assertion was not checked.

**Evidence**

> plans/backlog/p-du5zzobkqm-the-land-cas-test-against-a-manual-commit-races-a-fixed-1-5-s-sleep-and-fails-under-gate-load.md:19 - Done-when asks to reorder the manual commit inside that test and pass it under the full gate
> test/runner/land-vs-manual-commit.test.mjs - absent at HEAD; deleted whole (197 lines) by 4b667b497c, which also deleted src/runner/merge.mjs (landRunnerItem, the code under test)
> packages/land/rust/src/land.rs:1795 - on land-target-changed the land door returns TargetMoved and starts over from a fresh fetch (comment at lines 1789-1790), so the old test's expected rejection is no longer the door's outcome
> packages/git/rust/src/land.rs:720 - the Rust prepare still refuses with land-target-changed when the observed tip differs from the expected one
> packages/git/rust/tests/land.rs:498 - the Rust CAS-loss proof injects the concurrent ref move at the land-before-cas checkpoint, ordered by signal and not by a sleep

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load
> 
> 
> # Why
> 
> test/runner/land-vs-manual-commit.test.mjs 'without the hook (raw git outside fgOS), a manual commit that slips in before the land is detected by the CAS' commits after sleep(1500) and expects the land to have read the trunk tip first. In the full gate ticket c-1063-1796870563500 (2026-12-10, tip 01fe354d1e, a docs-only branch) it failed twice with 'Missing expected rejection' at 10.9 s and 5.0 s, against about 1.75 s in the 20 earlier passing gates; no land-path code changed between them. Under load the land reads the tip after the manual commit, sees no change and merges, so a docs-only branch's full gate goes red.
> 
> # Done when
> 
> The test orders the manual commit after the land has read the trunk tip by an observable signal (not a wall-clock sleep), and passes under the full gate at --test-concurrency=6 on a loaded machine.
> 
> # Notes
> 
> Found by the heads-records-and-doctor lead while closing phase 6. Gate log: .fgos/runtime/head-tickets/lead-forgent-261209-0854-heads-ece48/c-1063-1796870563500.log.

**Open point**

> What the row should now be: retired as obsolete (recommended: the flaky test no longer exists and the Rust CAS-loss proof uses no sleep to order the race), or re-aimed at a new proof for the Rust land door's retry when the trunk moves before prepare. A text search found no test asserting the literal land-target-changed; whether another test proves that retry under a different assertion was not checked.

Source: p-du5zzobkqm

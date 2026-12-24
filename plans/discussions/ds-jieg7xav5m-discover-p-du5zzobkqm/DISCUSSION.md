---
id: ds-jieg7xav5m
title: "Discovery: The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load"
status: open
source:
  - p-du5zzobkqm
created: 2026-12-24
case: wf-run-1798090926396-6b64a45d
---

# Discovery: The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test the item asks to fix was deleted with the Node Land runner, and Rust tests now cover a target that moves before the slotted prepare without a timed wait. Recommend closing the row as obsolete.

**Open: the missing point**

> What p-du5zzobkqm should become now that its test is gone: close the row as obsolete (recommended), or re-scope it to a named gap in the Rust land proofs. The tree has no test that its 'Done when' can be applied to.

**Evidence**

> test/runner/land-vs-manual-commit.test.mjs - does not exist at HEAD 53949ad407
> commit 4b667b497c (2026-12-16) - deleted that test while removing the Node Land runner and the approve/merge verbs; the item was created 2026-12-10
> packages/land/rust/tests/land.rs:441 - a before-merge-tree script moves the target between the attempt's read and its slotted prepare, ordered by the land itself and not by a sleep
> packages/land/rust/tests/land.rs:461 - a target that moves once is read again and the land is delivered
> packages/land/rust/tests/land.rs:488 - a target that moves on every attempt ends in land-retries-exhausted with nothing landed
> packages/land/rust/src/land.rs:1795 - the current land treats land-target-changed as TargetMoved and retries, so the old test's expected rejection is no longer the behaviour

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

> What p-du5zzobkqm should become now that its test is gone: close the row as obsolete (recommended), or re-scope it to a named gap in the Rust land proofs. The tree has no test that its 'Done when' can be applied to.

Source: p-du5zzobkqm

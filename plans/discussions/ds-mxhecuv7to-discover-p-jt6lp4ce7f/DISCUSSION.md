---
id: ds-mxhecuv7to
title: "Discovery: Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render"
status: settled
source:
  - p-jt6lp4ce7f
created: 2026-12-24
case: wf-run-1798105396204-0c54da76
---

# Discovery: Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item is unambiguous and appears already satisfied: both named tests show ok in six release logs made after the failure, and release runs c-3928463-1798053875947 (ended 2026-12-23T19:54Z) and c-3338451-1798071466330 (ended 2026-12-24T00:44Z) answered released. No code change is indicated; what remains is to confirm and close the row. The sync test timed out at its 15 s hook barrier in the full run and passed when rerun alone, so it may be intermittent under load (a hypothesis, not proven).

## 4. Quyết định đã chốt

**D1**

> Plan no code change unless one of the two tests fails again; close the row on the later release evidence.

**D2**

> Treat the rule-set failure as the same cause tracked by p-uckp5nct43; that row looks closable on the same evidence.

## Hand-off

**Outcome (the item as written)**

> Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render
> 
> 
> # Why
> 
> fgos release run (ticket c-1713439-1797695153911, 2026-12-19) answered checks-failed: the node suite failed "sync: controller death retains custody and recovers immutable commit without replay" and "in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy". Releasing has stopped until trunk is green again.
> 
> # Done when
> 
> Both tests pass on main under fgos coding test run --only node, and fgos release run gets past its checks.
> 
> # Notes
> 
> Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1713439-1797695153911.log. Raised as coordination-help 1eeff681215fd060.

**Verify command**

> fgos coding test run --only node

**Evidence**

> .fgos/runtime/head-tickets/supervisor-forgent/c-1713439-1797695153911.log:1594 - original sync failure was 'hook barrier was not reached: ' with empty stderr
> .fgos/runtime/head-tickets/supervisor-forgent/c-1713439-1797695153911.log:5926 - the sync test passed when the failed files were rerun alone
> .fgos/runtime/head-tickets/supervisor-forgent/c-1713439-1797695153911.log:6055 - the staged compiled rule set test failed again on the solo rerun, so that failure was deterministic staleness
> test/git/commit-parent-death.test.mjs:20 - the hook barrier deadline is 15000 ms
> test/setup/instruction-projections.test.mjs:449 - the failing assertion compares the staged rules.json with a fresh render
> .fgos/runtime/head-tickets/supervisor-forgent/c-3338451-1798071466330.log:1836 - sync immutable-commit test ok; line 5038 linked-worktree render test ok
> .fgos/runtime/head-tickets/supervisor-forgent/c-3928463-1798053875947.log:2221 - sync immutable-commit test ok; line 6477 linked-worktree render test ok
> .fgos/runtime/head-tickets/supervisor-forgent/c-3338451-1798071466330.json:1 - release run state done, outcome released
> .fgos/runtime/head-tickets/supervisor-forgent/c-2759099-1797773907134.log:2066 - on a later run the unknown-rejection variant of the sync test hit the same 'hook barrier was not reached' error

Source: p-jt6lp4ce7f

discussion: settled

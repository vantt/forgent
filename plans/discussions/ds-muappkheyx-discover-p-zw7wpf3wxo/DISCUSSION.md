---
id: ds-muappkheyx
title: "Discovery: A checkpoint can hold a valid footprint widen because it judges by the statuses in plan.md, not the recorded ones"
status: settled
source:
  - p-zw7wpf3wxo
created: 2026-12-24
case: wf-run-1798148699656-9f188c69
---

# Discovery: A checkpoint can hold a valid footprint widen because it judges by the statuses in plan.md, not the recorded ones

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The defect is confirmed by reading the code: the widen door applies plan_on_record before widen_refusal, while the checkpoint calls the same judge on plans read from plan.md text only. The checkpoint's frozen store view already holds plan:<dir>#phase-<id> statuses, so CheckpointPort only needs to expose them and render must apply them to both the before and after plans.

## 4. Quyết định đã chốt

**D1**

> Expose the recorded phase statuses through CheckpointPort from the frozen StoreSnapshot view, not from a fresh read, and apply them to both plans passed to widen_refusal (portfolio::plan_on_record can be reused).

**D2**

> Only phase statuses affect widen_refusal (units_of_phases reads phase status; the fast lane comes from the file), so the plan-level 'closed' test that picks kept-pending or dropped stays on plan.md and is out of scope.

**D3**

> The other places that construct CheckpointPort in apps/fgos/tests/backlog_checkpoint.rs take the new field in the same change.

**D4**

> The proof goes in apps/fgos/tests/backlog_checkpoint.rs; it should assert that the first checkpoint lands both the widened path and the rendered done status.

**D5**

> Remove the 'Limit:' sentence in section 4.2 of docs/platform/supervision/spec.md and add one changelog.d file, since the warning a user sees changes.

## Hand-off

**Outcome (the item as written)**

> A checkpoint can hold a valid footprint widen because it judges by the statuses in plan.md, not the recorded ones
> 
> 
> # Why
> 
> The widen door judges a widen with the plan and phase statuses of the work-item record (plan_on_record in run_widen). fgos backlog checkpoint calls the same judge, widen_refusal, with the statuses written in plan.md. When a phase is recorded done but not yet rendered, the door accepts a path that phase also lists in the same wave, and the next checkpoint holds the widen as widen-breaks-plan and tells the lead to withdraw it, although it is valid. The checkpoint after that applies it, so nothing is lost, but the warning gives wrong advice.
> 
> # Done when
> 
> The checkpoint judges a pending widen with the same recorded phase statuses as the widen door, and a test in apps/fgos/tests/backlog_checkpoint.rs shows a widen that shares a path with a phase recorded done but still unfinished in plan.md landing in the first checkpoint. The limit sentence in section 4.2 of docs/platform/supervision/spec.md is removed.
> 
> # Notes
> 
> Found by reading the code while leading plan 261216-1927-withdraw-a-pending-footprint-widen; not seen live. The checkpoint reaches the record only through CheckpointPort, which has no phase statuses today.

**Verify command**

> cargo test -p fgos --test backlog_checkpoint

**Evidence**

> apps/fgos/src/wiring/supervision.rs:6564 - run_widen applies portfolio::plan_on_record to the candidate and standing plans before calling widen_refusal
> apps/fgos/src/wiring/backlog_checkpoint.rs:720 - render calls widen_refusal on read_plan of plan.md text, with no recorded statuses
> apps/fgos/src/wiring/backlog_checkpoint.rs:224 - CheckpointPort has no member that returns phase statuses
> apps/fgos/src/wiring/backlog_checkpoint.rs:3513 - checkpoint_done_plans already reads artifact statuses by plan: address from the frozen StoreSnapshot view
> packages/supervision/rust/src/portfolio.rs:659 - plan_on_record replaces a phase status with the recorded one for plan:<dir>#phase-<id>
> packages/supervision/rust/src/portfolio_verdict.rs:339 - a done or withdrawn phase claims no footprint, so it cannot collide
> apps/fgos/tests/backlog_checkpoint.rs:4823 - the driver tests construct CheckpointPort by hand, as do lines 3931 and 5440
> docs/platform/supervision/spec.md:240 - the 'Limit:' sentence that the item asks to remove

Source: p-zw7wpf3wxo

discussion: settled

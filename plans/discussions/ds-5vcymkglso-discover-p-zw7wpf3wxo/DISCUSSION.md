---
id: ds-5vcymkglso
title: "Discovery: A checkpoint can hold a valid footprint widen because it judges by the statuses in plan.md, not the recorded ones"
status: settled
source:
  - p-zw7wpf3wxo
created: 2026-12-24
case: wf-run-1798148143533-f03b88a5
---

# Discovery: A checkpoint can hold a valid footprint widen because it judges by the statuses in plan.md, not the recorded ones

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Confirmed by reading the code. run_widen applies portfolio::plan_on_record to both plans before widen_refusal; the checkpoint's render passes plain read_plan results to the same judge. The judge ignores claims of phases that are done or withdrawn, so a stale plan.md status produces a false widen-breaks-plan. The record facts needed are already in the frozen store view; CheckpointPort just does not expose them. No product decision is open.

## 4. Quyết định đã chốt

**D1**

> Give CheckpointPort the recorded artifact facts from the same frozen read that supplies pending files and widens, and apply portfolio::plan_on_record to both `before` and `after` in render, so the door and the checkpoint share one overlay rule (a phase with no recorded status keeps its plan.md status).

**D2**

> Keep the file-based `closed` check (plan status done or withdrawn, deciding whether a breaking widen is dropped or kept) unchanged: the item asks for phase statuses, and new_blocking_findings does not read the plan status.

**D3**

> Update the existing CheckpointPort constructors in apps/fgos/tests/backlog_checkpoint.rs, and add the proof beside the existing breaking-widen test.

**D4**

> Remove only the 'Limit:' sentence in section 4.2 of docs/platform/supervision/spec.md, and add a changelog.d file because the checkpoint warning behaviour is visible to users.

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

> apps/fgos/src/wiring/supervision.rs:6560 - run_widen reads the record and applies plan_on_record to the candidate and standing plans before widen_refusal
> apps/fgos/src/wiring/backlog_checkpoint.rs:721 - the checkpoint passes read_plan results, with plan.md statuses, straight to widen_refusal
> apps/fgos/src/wiring/backlog_checkpoint.rs:224 - CheckpointPort has no field for artifact or phase statuses
> apps/fgos/src/wiring/backlog_checkpoint.rs:1497 - freeze stores a Frozen read whose view holds the record's artifacts
> apps/fgos/src/wiring/backlog_checkpoint.rs:1563 - with_record_port is the one production constructor of CheckpointPort
> packages/supervision/rust/src/portfolio.rs:632 - plan_on_record replaces each phase status with the recorded one where the record holds one
> packages/supervision/rust/src/portfolio_verdict.rs:339 - a done or withdrawn phase claims no paths
> apps/fgos/tests/backlog_checkpoint.rs:4823 - the test stand-in builds CheckpointPort; another constructor is at line 3931
> apps/fgos/tests/backlog_checkpoint.rs:5249 - existing proof of a plan-breaking widen at checkpoint
> docs/platform/supervision/spec.md:240 - section 4.2 carries the limit sentence to remove

Source: p-zw7wpf3wxo

discussion: settled

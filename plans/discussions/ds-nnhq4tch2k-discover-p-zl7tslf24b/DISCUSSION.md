---
id: ds-nnhq4tch2k
title: "Discovery: No-waiting-on-people review unit hardening and live proof"
status: open
source:
  - p-zl7tslf24b
created: 2026-12-24
case: wf-run-1798143014133-da33531b
---

# Discovery: No-waiting-on-people review unit hardening and live proof

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The hardening items are named well enough for a planner to fix or drop each one. The live proof the row requires cannot be planned as written. Row p-7b6bx27ggp owes the same proof. Findings delivery to the queue appears already observed on 2026-12-10, but the planner-start half has no confirmed event id, and the newest standing order has no numbered step for the keeper to act on.

**Open: the missing point**

> How this row gets its live proof of criterion 8. (A, recommended) Leave the proof to p-7b6bx27ggp, link the two rows, and keep this row to the hardening items; this changes this row's Done when. (B) The owner adds a dated standing order with a numbered step naming a bindable row, settled discussion or draft plan, then the next keeper tick under the lead cap is observed; cost is one owner order. (C) Accept the keeper's pick of p-6rrwwlke77 on 2026-12-09 as the planner-start proof; its event id was not confirmed here and the supervisor report says no planner for it was live.

**Evidence**

> plans/backlog/p-zl7tslf24b-no-waiting-on-people-review-unit-hardening-and-live-proof.md:20 - Done when requires each named item fixed or dropped and a recorded live proof of criterion 8
> plans/backlog/p-7b6bx27ggp-prove-live-that-the-keeper-starts-the-standing-order-s-next-planner-and-that-a-passing-hourly-review-delivers-its-findings-to-the-supervisor-queue.md:20 - another proposed row requires both halves of the same live proof
> plans/discussions/ds-xh7z7mvnif-discover-p-7b6bx27ggp/DISCUSSION.md:23 - discovery of that row ended unclear on which standing-order step to prove the planner start on
> plans/standing-orders.md:7 - the newest order section (2026-12-24 15:34) holds no numbered step
> plans/reports/review-261210-1443-periodic-review-unit-run-1796888306878-0ea140f1.md:29 - a periodic review listed findings
> plans/reports/supervisor-261210-1533-wake-release-rolled-back.md:12 - lines 12-16 handle queue events matching those findings
> plans/reports/supervisor-261209-1122-wake-drain.md:17 - the keeper picked p-6rrwwlke77 for a planner; no planner for it was live
> packages/supervision/rust/src/keep.rs:685 - still open: an undeliverable finding is recorded as a problem and the review is cleared, so it is not raised again
> packages/supervision/rust/src/keep.rs:759 - still open: the finding event id includes the unit run id, so the same finding from a later review is a new event
> packages/questions/rust/src/refcheck.rs:101 - still open: a discussion ref is matched by topic, not by the minted ds- id
> docs/platform/supervision/spec.md:125 - urgent still means plan priority P0 only; a wider definition is recorded as named debt
> plans/261208-1813-no-waiting-on-people/reports/closing.md:60 - review findings 6, 7 and 8 deferred at land
> plans/261208-1813-no-waiting-on-people/reports/live-m1.md:18 - questions ask from a discussion worktree refused that worktree's .fgos copy (current behaviour not re-verified)

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> No-waiting-on-people review unit hardening and live proof
> 
> 
> # Why
> 
> The plan closed with debt that has no row: the wider definition of urgent, the review findings 6, 7 and 8 deferred at land, the shaper frictions, and the behaviour that drops an undeliverable finding. Criterion 8 (core) was never met live and question q-5d5j4p3mjs was cancelled, not answered.
> 
> # Done when
> 
> Each named item is fixed or dropped on purpose, and a live proof of criterion 8 is recorded.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> How this row gets its live proof of criterion 8. (A, recommended) Leave the proof to p-7b6bx27ggp, link the two rows, and keep this row to the hardening items; this changes this row's Done when. (B) The owner adds a dated standing order with a numbered step naming a bindable row, settled discussion or draft plan, then the next keeper tick under the lead cap is observed; cost is one owner order. (C) Accept the keeper's pick of p-6rrwwlke77 on 2026-12-09 as the planner-start proof; its event id was not confirmed here and the supervisor report says no planner for it was live.

Source: p-zl7tslf24b

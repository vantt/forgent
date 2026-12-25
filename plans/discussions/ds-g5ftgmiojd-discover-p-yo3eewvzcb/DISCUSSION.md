---
id: ds-g5ftgmiojd
title: "Discovery: fgos backlog checkpoint does not re-render a phase status set back from parked to ready"
status: settled
source:
  - p-yo3eewvzcb
created: 2026-12-24
case: wf-run-1798148839194-da55c717
---

# Discovery: fgos backlog checkpoint does not re-render a phase status set back from parked to ready

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Checkpoint patches a phase row only when the stored id equals the table id exactly. The door checks the address shape and status transition, not that the row exists, so `#phase-05` creates a second artifact beside `#phase-5` that is never rendered. Fix at the set door: refuse a phase id that the plan's phase table does not have.

## 4. Quyết định đã chốt

**D1**

> Refuse the unknown phase id and name the table's ids in the refusal; do not silently normalize `05` to `5`, because phase ids are free strings.

**D2**

> Refuse only when the plan file is readable and has a phase table that lacks the id; leave the checkpoint's reverse load, which takes ids from the table, unchanged.

**D3**

> Keep the item's parked-then-ready checkpoint test with a matching id as the render proof, extending an existing checkpoint test if one already owns that behaviour.

**D4**

> Before fixing, the implementer confirms from the event record that the 2026-12-19 set addressed `#phase-05`.

## Hand-off

**Outcome (the item as written)**

> fgos backlog checkpoint does not re-render a phase status set back from parked to ready
> 
> 
> # Why
> 
> On 2026-12-19 phase-05 of plan 261217-2011-macos-node-suite-portable was set ready through the door (store answers ready), yet two checkpoints (db93bc5dec and c41b2d46d9) left plan.md showing parked; the lead loops on plan check waiting for a render that never comes.
> 
> # Done when
> 
> A checkpoint after a phase status change through fgos backlog set renders that status into the plan phase table, proven by a test that sets parked then ready and checks the render.
> 
> # Notes
> 
> Related: p-zw7wpf3wxo (checkpoint judges widens by plan.md statuses). Found by the supervisor on help event 65abea2f6f126019.

**Verify command**

> cargo test -p fgos --test backlog_door --test backlog_checkpoint

**Evidence**

> packages/work-item/rust/src/render/artifact.rs:275 - patch_phase_table looks up `phase:<row.id>` by exact table id and skips the row otherwise
> packages/work-item/rust/src/render/artifact.rs:117 - the row id is the first cell's text, not normalized
> apps/fgos/src/wiring/backlog_door.rs:825 - set_artifact runs check_artifact_status and appends the event without reading the plan's phase table
> packages/work-item/rust/src/model/artifact.rs:83 - an artifact with no current status accepts any status in the vocabulary
> packages/work-item/contracts/work-item-vocabulary.v2.json:58 - the phase address pattern accepts any id string
> .fgos/cache/work-render.json - holds both `261217-2011-macos-node-suite-portable#phase-05` and `#phase-5`
> plans/261217-2011-macos-node-suite-portable/plan.md:155 - the phase 5 row read parked at db93bc5dec, 7032ac46b0 and c41b2d46d9, ready at c03ada2141 and done at bd2fb8c365, so a later checkpoint did render the row

Source: p-yo3eewvzcb

discussion: settled

---
id: ds-5czvp3euhd
title: "Discovery: Backlog checkpoint cannot land plan.md renders: land guard refuses them claim-not-held"
status: settled
source:
  - p-s2isys3hlh
created: 2026-12-24
case: wf-run-1798149037215-8952c1fe
---

# Discovery: Backlog checkpoint cannot land plan.md renders: land guard refuses them claim-not-held

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A checkpoint must land the record's render of a plan that nobody holds a claim on, done plans included, and a claim line added by hand or by a branch must stay refused claim-not-held. The `base: claim-not-held` text has the field-prefixed form of the checkpoint's reverse-load classifier, not the form of the land's plan guard. The likely path, not reproduced, is that the record still holds a claim on those done plans, which switches off the tip-equal claim filter; planning must prove this before choosing the fix.

## 4. Quyết định đã chốt

**D1**

> Fix target is the checkpoint reverse load and, if needed, the record's claim state; plan_guard's claim rule keeps refusing branch edits.

**D2**

> Treat the item's attribution to plan 261217-2113 as an unproven hypothesis. Prove the cause by reproduction first, including whether the record holds a claim on the five plans and which release ran the 2026-12-18 checkpoint.

**D3**

> All five plan.md files read status done at the current checkout and still carry a base line, so measure 'render from the record' again before acting on the stale-status description.

## Hand-off

**Outcome (the item as written)**

> Backlog checkpoint cannot land plan.md renders: land guard refuses them claim-not-held
> 
> 
> # Why
> 
> On 2026-12-18 `fgos backlog checkpoint` (main 019b8343be) skipped five rendered plan.md files with land-reverse-load-refused, base: claim-not-held (plans 261122-2110-coach-agent-and-observe-views, 261124-1026-harden-next-round, 261125-1125-orchestration-skeleton-players, 261205-1429-workflow-chaining-by-declared-artifacts, 261217-2113-land-plan-guard-reads-declared-plan-models). The checkpoint is the only door that renders plan frontmatter from the record, so these files keep stale status (coach plan.md still reads its old render while the record says done). Likely introduced by the land guard that reads declared plan models (plan 261217-2113, c07546d7a6).
> 
> # Done when
> 
> A checkpoint run lands the rendered frontmatter of a plan with no held claim (including a done plan), while a branch that hand-adds a claim line is still refused claim-not-held; the five files above render from the record.
> 
> # Notes
> 
> Coordination event 58ca5ba6ab77dd7c. Seen by head:supervisor-forgent.

**Verify command**

> cargo test -p fgos --test backlog_checkpoint

**Evidence**

> apps/fgos/src/wiring/backlog_checkpoint.rs:2612 - a reverse-load refusal is formatted as '<path>: <field>: <reason>' and the file is skipped with land-reverse-load-refused (line 2638)
> apps/fgos/src/wiring/backlog_checkpoint.rs:2361 - the tip's claim fields are read for filtering only when the record holds no claim on the plan (when a render ledger entry exists)
> apps/fgos/src/wiring/backlog_checkpoint.rs:2437 - a claim change equal to the tip is dropped only when claim_tip is present
> packages/work-item/rust/src/render/diff.rs:298 - any other changed claim field of a plan is refused through check_claim_fact_path
> packages/work-item/rust/src/model/artifact.rs:116 - every non-claim write path answers claim-not-held
> packages/supervision/rust/src/plan_guard.rs:165 - the land guard's refusal reads 'changes its `base` claim line', a different message form
> packages/work-item/rust/src/render/artifact.rs:259 - the render removes claim lines the record does not hold once it knows the plan
> CHANGELOG.md:215 - v0.2.0-rc.40 already fixed the unclaimed-plan case of the same symptom
> apps/fgos/tests/backlog_checkpoint.rs:4412 - existing proof for an unclaimed plan whose base landed on trunk after the last render
> plans/261122-2110-coach-agent-and-observe-views/plan.md:67 - a done plan still carries a base line (status done at line 4)

Source: p-s2isys3hlh

discussion: settled

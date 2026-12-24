---
id: ds-2wtoh47ykq
title: "Discovery: Land a plan-only change without the plan-status check refusing ak-plan's pending status"
status: open
source:
  - p-efs4d6tw4k
created: 2026-12-24
case: wf-run-1798073884329-945b5e7b
---

# Discovery: Land a plan-only change without the plan-status check refusing ak-plan's pending status

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> `fgos land` no longer runs any plan-status check. The check is `fgos coding plan check` in pre-land verification, and it already refuses `pending` with the accepted values and the fix, owned by a test. That meets the second option of 'Done when', but not the title or 'without a hand edit'.

**Open: the missing point**

> Which outcome is wanted: (A, recommended) close the item as already met, with `pending` still rewritten to `draft` by hand before pre-land verification; or (B) accept or map ak-plan's statuses so no edit is needed, which changes the plan contract and its test, and needs a decision on whether the supervisor's plan reader also accepts them.

**Evidence**

> packages/land/rust/src/land.rs:8 - the land door runs no command and reads no plan file
> packages/land/rust/tests/land.rs:2601 - a land succeeds while trunk holds an invalid plan
> .fgos/config.yaml:374 - `coding plan check --diff` is the plan-contract check in verify.checks
> domains/coding/AGENTS.md:38 - pre-land verification runs that check before `fgos land`
> domains/coding/rust/src/plan/rules.rs:223 - the refusal lists the accepted statuses and says which to write (pending -> draft, line 204)
> domains/coding/rust/tests/plan_check.rs:1235 - a test owns that a legacy `pending` plan fails with `write "draft"`
> core/skills/_shared/plan-contract.md:70 - the contract states that a legacy or missing status fails
> packages/supervision/rust/src/portfolio.rs:367 - the supervisor's plan reader also refuses a status outside the vocabulary
> .fgos/config.yaml:498 - land gates were removed by plan 261215-1220, after the item was filed

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Land a plan-only change without the plan-status check refusing ak-plan's pending status
> 
> 
> # Why
> 
> On 2026-12-15 a land carrying only plan files still ran the plan-status check. ak-plan writes `status: pending` in plan.md frontmatter, fgOS does not accept that value, and the land was refused; the agent fixed the status by hand. Every plan written by ak-plan meets this on its first land. Recorded as friction class land-plan-status-rejects-ak-plan-pending (subject backlog:land-plan-only-status-check).
> 
> # Done when
> 
> A plan written by ak-plan (status: pending) lands through `fgos land` without a hand edit: either the status check maps ak-plan's statuses onto fgOS's, or it names the accepted values and the fix in its refusal. A test owns the behaviour.
> 
> # Notes
> 
> Check first where the plan-status check lives in the land gates and which statuses ak-plan writes (pending, in-progress, completed).

**Open point**

> Which outcome is wanted: (A, recommended) close the item as already met, with `pending` still rewritten to `draft` by hand before pre-land verification; or (B) accept or map ak-plan's statuses so no edit is needed, which changes the plan contract and its test, and needs a decision on whether the supervisor's plan reader also accepts them.

Source: p-efs4d6tw4k

---
id: ds-3lyloqtojo
title: "Discovery: The plan-file guard's claim-line rule is not covered on branch lands the way its paths rule is"
status: settled
source:
  - p-3wx2u7adyr
created: 2026-12-24
case: wf-run-1798075381397-be61fe51
---

# Discovery: The plan-file guard's claim-line rule is not covered on branch lands the way its paths rule is

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The done-when is unambiguous (a test proves the claim-line rule on a branch land, or the rule is retired with a reason), and the first branch is already satisfied in the working tree: a CLI proof on `fgos land`, a port proof on the branch-land arm, and the rule's own byte cases. Planning needs no code change, only a thin plan that cites this evidence so the row can close. The tests were read, not run.

## 4. Quyết định đã chốt

**D1**

> Keep the claim-line rule; do not retire it, because it is wired on branch lands and proven.

**D2**

> Add no new test (one owning proof per behaviour); close the row through a thin plan citing the existing proofs after running the verify command outside a confined gate, since the CLI test skips when confined.

**D3**

> 'Paths rule' is not defined in the item or the originating closing report; the verdict does not depend on it, because the done-when names only the claim-line rule on a branch land.

## Hand-off

**Outcome (the item as written)**

> The plan-file guard's claim-line rule is not covered on branch lands the way its paths rule is
> 
> 
> # Why
> 
> Phase p6 of land-trunk-transaction-only found that the claim-line rule of the plan-file guard has no proof on branch lands, while the paths rule does.
> 
> # Done when
> 
> A test proves the claim-line rule on a branch land, or the rule is retired with its reason recorded.
> 
> # Notes
> 
> Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.

**Verify command**

> cargo test -p fgos-supervision --test plan_guard a_branch_that_writes_a_plan_claim_line && cargo test -p fgos --test supervision_verbs a_branch_land_that_writes_a_plan_claim_line

**Evidence**

> apps/fgos/tests/supervision_verbs.rs:1922 - a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves runs `fgos land`, expects claim-not-held and an unmoved origin (skips under OS confinement, line 1923)
> apps/fgos/src/wiring/head_relay.rs:2208 - the branch-land port test refuses branch `claims` with claim-not-held and passes a body-only branch at line 2211
> apps/fgos/src/wiring/head_relay.rs:670 - the Branch arm judges each changed plan file with claim: true against the merge base; the Paths arm sets claim: false (line 658)
> apps/fgos/src/wiring/land.rs:284 - the land consent step calls plan_file_change_at with PlanFileLand::Branch
> packages/supervision/rust/tests/plan_guard.rs:227 - a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass owns the rule's cases
> plans/261217-2113-land-plan-guard-reads-declared-plan-models/reports/lead-261218-0011-closing-report.md:35 - reports the CLI and head-frame proofs ran, with a mutation check turning them red
> plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md:74 - the originating follow-up: the claim-line rule on branch lands is not covered

Source: p-3wx2u7adyr

discussion: settled

---
id: ds-5jkbujnott
title: "Discovery: The coding workflow lets a plan be called validated without a validation step, and its consent subject is documented wrongly"
status: open
source:
  - p-uz3hc7gz37
created: 2026-12-24
case: wf-run-1798125451984-19e72098
---

# Discovery: The coding workflow lets a plan be called validated without a validation step, and its consent subject is documented wrongly

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Parts of the problem remain (in coding/plan both shape-plan and validate-plan declare plan-validated, and there is no plan-shaped milestone), but the row's done-when no longer matches the tree. coding/feature was replaced by six short workflows; integrate already has a verify-receipt MUST; plan-validated has no human-consent row; and review-item binds differently in coding/review and coding/deliver.

**Open: the missing point**

> The owner has to restate what this row still asks for. (1) Split plan-shaped from plan-validated in coding/plan, or close that concern another way. (2) Whether the in-flight consent question and its test are dropped, since no plan-validated consent MUST row or coding/feature definition ships today. (3) Whether a review-item verdict in coding/deliver should bind to a milestone, given RUL-WF-33 lets it read a piece before child-verified. (4) Whether validate-plan should still move from the reviewed pattern to rfc. (5) What the workflow.md:428 correction now targets: the old file is gone, and RUL-WF-12 says the coding frame is set at validateApprove while fast-lane plans take no such grant. No recorded owner answer was found by searching tracked files; the live question store could not be listed. Dependencies p-djznnfrbbe, p-tqbcrown4m and p-shtdt7wpfh are still proposed (p-3ydqquajy2 is done).

**Evidence**

> domains/coding/workflows/plan.yaml:45 - plan-validated (subject plan.md) is acceptedBy reviewer and owner; there is no plan-shaped milestone
> domains/coding/workflows/plan.yaml:47 - shape-plan (solo, proof none) declares produces: [plan-validated]
> domains/coding/workflows/plan.yaml:48 - validate-plan declares the reviewed pattern, not rfc
> domains/coding/workflows/plan.yaml:57 - the only MUST row on plan-validated in coding/plan is validate-report-shape (verify-receipt); there is no human-consent row
> packages/workflow/rust/src/admission/port.rs:319 - the evidence-shape check applies only to activities whose proof asks for one, so shape-plan (proof none) is not subject to it; whether a solo shape-plan settle satisfies the verify-receipt MUST was not proven by a run
> domains/coding/workflows/deliver.yaml:62 - deliver's plan-validated comes from check-plan and is accepted by a reviewer only
> domains/coding/workflows/deliver.yaml:70 - review-item still declares produces: []
> domains/coding/workflows/review.yaml:31 - in coding/review, review-item produces reviewed
> domains/coding/workflows/deliver.yaml:72 - integrate has operation none and unit kind integrate
> domains/coding/workflows/deliver.yaml:90 - integration-receipt MUST already requires a verify receipt on integrated
> docs/platform/workflow/spec.md:370 - RUL-WF-33: review-item needs only plan-validated so it can read a piece before it is verified
> docs/platform/workflow/spec.md:574 - six short workflows replace feature.yaml and bugfix.yaml
> docs/platform/workflow/spec.md:323 - RUL-WF-12: the coding frame is set at validateApprove
> docs/platform/supervision/spec.md:85 - a lane: fast plan takes no validateApprove grant
> docs/platform/workflow/spec.md:10 - the coding cutover (wf-coding-cutover) is not done
> core/config-standard/runner.yaml:713 - rfc is a shipped pattern name, not a workflow
> plans/261023-1619-collaboration-degree-spec/part-b-evidence-hardening.md:41 - the owner question for B8 is listed as open
> plans/261204-0552-tier-7-domain/plan.md:64 - tier 7 left this row out as an owner question depending on p-tqbcrown4m and p-shtdt7wpfh

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The coding workflow lets a plan be called validated without a validation step, and its consent subject is documented wrongly
> 
> 
> # Why
> 
> Restructure: split `plan-shaped` from `plan-validated`; `validate-plan` on `rfc`; declared units for `fix-verify-red`; `integrate` with a verify requirement; decide which milestone a light `review-item` verdict binds to (today `produces: []`); the two MUST rows on `plan-validated` and their in-flight effect (no `plan.md`-bound consent exists until the cutover, which blocks `implement-item` on in-flight coding cases); and correct `workflow.md:428` (consent subject is `plan.md`, not the decisions artifact) as a superseding decision. Review findings: C-F4, A-F2, packet F8, red-team F5 (consent subject), unresolved question 2 of the contracts reviewer. Owner question: accept that `plan-validated` cannot be achieved with consent on in-flight coding cases until the coding cutover? Source: plans/261023-1619-collaboration-degree-spec/part-b-evidence-hardening.md B8; owner 2026-10-24 18:09 opened item by item. Dependencies: last, because it is the consumer of p-djznnfrbbe, p-3ydqquajy2, p-tqbcrown4m and p-shtdt7wpfh; relates to `wf-coding-cutover`.
> 
> # Done when
> 
> The coding workflow declares `plan-shaped` and `plan-validated` as separate milestones with their MUST rows, `rfc` runs `validate-plan`, `integrate` requires a verify receipt, and a light `review-item` verdict binds to a named milestone; a test shows the in-flight effect on an existing coding case as the owner accepted it; `workflow.md:428` is corrected by a superseding decision
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> The owner has to restate what this row still asks for. (1) Split plan-shaped from plan-validated in coding/plan, or close that concern another way. (2) Whether the in-flight consent question and its test are dropped, since no plan-validated consent MUST row or coding/feature definition ships today. (3) Whether a review-item verdict in coding/deliver should bind to a milestone, given RUL-WF-33 lets it read a piece before child-verified. (4) Whether validate-plan should still move from the reviewed pattern to rfc. (5) What the workflow.md:428 correction now targets: the old file is gone, and RUL-WF-12 says the coding frame is set at validateApprove while fast-lane plans take no such grant. No recorded owner answer was found by searching tracked files; the live question store could not be listed. Dependencies p-djznnfrbbe, p-tqbcrown4m and p-shtdt7wpfh are still proposed (p-3ydqquajy2 is done).

Source: p-uz3hc7gz37

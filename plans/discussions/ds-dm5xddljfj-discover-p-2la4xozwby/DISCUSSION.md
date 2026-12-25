---
id: ds-dm5xddljfj
title: "Discovery: Driving measure 6 (defect detection latency) has no source (observe, coding driving; priority low; the owner chose one row per unmeasured driving measure)"
status: settled
source:
  - p-2la4xozwby
created: 2026-12-25
case: wf-run-1798159786125-69267566
---

# Discovery: Driving measure 6 (defect detection latency) has no source (observe, coding driving; priority low; the owner chose one row per unmeasured driving measure)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Declare the span kind fgos.plan.defect.detected (subject plan) in the coding domain's kinds file, name the fail-open `fgos metrics record` call where defects are detected (plan validation, and the lead's diff review and wave verification), drop the unmeasured row from the m6 definition, and prove rows on the fixture plan. No Observe source changes. Head personas lead and planner hold no `metrics record` grant, so live records from them will be refused; the fixture criterion does not depend on that, and widening a grant needs its own owner question.

## 4. Quyết định đã chốt

**D1**

> Follow the m5 shape: one record per defect through `fgos metrics record --json -`, fail-open, never changing the verdict; the kind is declared in domains/coding/observe/kinds/coding.json, never in Observe.

**D2**

> `ts` is the instant the faulty text or code entered (the commit that introduced it) and `endTs` is the detection. The caller must pass `ts`, because the door fills a missing one with the current time. Planning should settle that an unknown entry instant writes no record rather than a guessed one.

**D3**

> The current m6 definition groups by ref:plan with `span`, which answers the envelope from the earliest entry to the latest detection of a plan, not a latency per defect. It meets the done condition as written; planning may refine the definition (a domain file) without touching Observe source.

**D4**

> Widening a persona's `metrics record` grant is outside this item: it is a trust boundary, and the planner case is already tracked as p-uo7fhtt4lg. If planning wants live records from a lead, that is a beyond-the-rule question for the plan's approval.

## Hand-off

**Outcome (the item as written)**

> Driving measure 6 (defect detection latency) has no source (observe, coding driving; priority low; the owner chose one row per unmeasured driving measure)
> 
> 
> # Why
> 
> The definition `m6-detection-latency.query.json` requires `fgos.plan.defect.detected` as a span from the moment a defect entered to the moment it was found; no producer emits it, so the measure answers `unmeasured`.
> 
> # Done when
> 
> Whoever detects a defect (review, verify, validation) writes `fgos.plan.defect.detected` as a span with the entry instant as `ts` and the detection as `endTs`, declared at the place of use and ref'd to the plan; the m6 definition answers rows on a fixture plan; no Observe source file changes.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos --test driving_definitions

**Evidence**

> domains/coding/observe/definitions/m6-detection-latency.query.json:1 - requires fgos.plan.defect.detected, groups by ref:plan, aggregates span and count, and carries an unmeasured reason row
> domains/coding/observe/kinds/coding.json:12 - declares fgos.plan.defect.found; no defect.detected kind is declared in this file
> domains/coding/observe/README.md:22 - the m5 kind table row and its writer, the pattern to extend
> apps/fgos/tests/driving_definitions.rs:400 - the owning test asserts m6 is kind-undeclared, so that assertion must be replaced with row assertions
> packages/observe/rust/src/metrics_cli/record.rs:50 - `ts` defaults to now only when the caller omits it
> packages/observe/rust/src/record/types/mod.rs:95 - the record accepts an optional endTs
> docs/platform/observe/spec.md:148 - span is the seconds from the earliest start to the latest end of a group
> domains/coding/skills/fgos-coding-validating/SKILL.md:95 - the validation step already records each defect found, ref'd to the plan
> domains/coding/skills/fgos-coding-delivering/SKILL.md:54 - the lead's diff review is where code defects are detected; line 62 is the wave verification
> packages/session-host/contracts/head-permissions.v1.json:147 - the only `metrics record` allow row in the file; the lead (line 55) and planner (line 77) rule lists have none

Source: p-2la4xozwby

discussion: settled

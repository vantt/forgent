---
id: ds-2ci5hje5im
title: "Discovery: Measure over the next 10 closed plans whether an inherited red still held a plan (plan 1502 criterion 6)"
status: settled
source:
  - p-y6vb27xlj4
created: 2026-12-24
case: wf-run-1798104465223-34024215
---

# Discovery: Measure over the next 10 closed plans whether an inherited red still held a plan (plan 1502 criterion 6)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The measurement can run now: plan 1502 is done and far more than 10 later plans are done. The remaining choices (which 10, what counts as held) follow from the text of criterion 6 and need no owner.

## 4. Quyết định đã chốt

**D1**

> Population: the first 10 plans, in the order they reached status done after plan 261218-1502, that have a closing report and whose closing gate was fgos release check. List every plan skipped and why (a fast-lane plan closes at branch land; some runs replaced the check by owner order).

**D2**

> Held by an inherited red: red not caused by the plan's change stopped or delayed its land or close (noNewRed false, a wait, or an owner question). Include red already on trunk but labelled introduced, such as a flaky test, and count it separately from red labelled inherited.

**D3**

> Widening the 20 s settled_ticket bound is an optional note outside Done when; it is not part of this item.

## Hand-off

**Outcome (the item as written)**

> Measure over the next 10 closed plans whether an inherited red still held a plan (plan 1502 criterion 6)
> 
> 
> # Why
> 
> Plan 261218-1502 made release check name each red check's origin and answer noNewRed, so a trunk red no longer holds a plan. Criterion 6 (debt-ok) asks to confirm it over the next 10 closed plans; it can only be measured after they close.
> 
> # Done when
> 
> The closing reports of the next 10 closed plans are read and the count of plans held by an inherited red is recorded, with any case traced to its cause.
> 
> # Notes
> 
> Debt from plan:261218-1502-review-findings-and-red-origin (p-fitrhijwu5). Also consider widening the head-request fixture's 20 s settle bound: a red ticket now makes two checkouts and timed out once at load ~80.

**Verify command**

> grep -qE '^Plans held by an inherited red: [0-9]+ of 10' plans/reports/measure-inherited-red-p-y6vb27xlj4.md

**Evidence**

> plans/261218-1502-review-findings-and-red-origin/plan.md:115 - criterion 6 [debt-ok]: read the closing reports of the next 10 closed plans for an inherited red that held a plan; expected none
> plans/261218-1502-review-findings-and-red-origin/plan.md:4 - status is done; a search for done plans shows dozens of plans dated 261219 to 261224
> core/instructions/ready-plan-runs-unattended.md:1 - a fast-lane plan closes at branch land and does not run fgos release check --worktree
> plans/261220-1727-goal-chain-themes-and-goals/reports/integration-261220-1727.md:18 - the release check was not run by owner order; noNewRed there is a verify comparison
> plans/261222-1138-value-facts-intake-discover/reports/closing.md:29 - candidate case: a flaky test labelled introduced gave noNewRed false and the owner was asked
> plans/261218-1502-review-findings-and-red-origin/reports/closing-261218-2201-red-check-origin.md:80 - the 20 s bound is recorded as optional and not done
> packages/run-supervisor/rust/tests/head_request.rs:973 - fn settled_ticket waits 20 s

Source: p-y6vb27xlj4

discussion: settled

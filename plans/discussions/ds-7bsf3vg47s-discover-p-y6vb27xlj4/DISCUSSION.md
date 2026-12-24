---
id: ds-7bsf3vg47s
title: "Discovery: Measure over the next 10 closed plans whether an inherited red still held a plan (plan 1502 criterion 6)"
status: settled
source:
  - p-y6vb27xlj4
created: 2026-12-24
case: wf-run-1798104376914-f0a4d6b1
---

# Discovery: Measure over the next 10 closed plans whether an inherited red still held a plan (plan 1502 criterion 6)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Read the closing reports of the first 10 plans closed after plan 261218-1502, count the plans held by an inherited red, and trace each case to its cause. The origin and noNewRed mechanism exists and later closing reports already cite it.

## 4. Quyết định đã chốt

**D1**

> Proposed: take the 10 plans in the order they reached done after the noNewRed release check was in use, and list their ids in the report.

**D2**

> Proposed: a plan was held by an inherited red when its close or land waited or was retried because of a check that was also red at the branch point.

**D3**

> Proposed: fast-lane plans count among the 10 but are marked, because they close at branch land without running release check.

**D4**

> Widening the 20 s settle bound of the head-request fixture is an optional note, not part of Done when, so it is outside the footprint.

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

> grep -Eq '^Plans held by an inherited red: [0-9]+ of 10$' plans/261218-1502-review-findings-and-red-origin/reports/inherited-red-10-plans.md

**Evidence**

> plans/backlog/p-y6vb27xlj4-measure-over-the-next-10-closed-plans-whether-an-inherited-red-still-held-a-plan-plan-1502-criterion-6.md:20 - done when the closing reports of the next 10 closed plans are read and the count is recorded, with causes
> plans/261218-1502-review-findings-and-red-origin/plan.md:115 - criterion 6 is debt-ok and asks the same reading
> CHANGELOG.md:174 - release check names each red check's origin and reports noNewRed
> packages/session-host/rust/src/release.rs:1212 - mark_origins judges each red check against the branch point
> plans/261224-0811-git-ledger-archived-by-age/reports/lead-261224-1350-closing-report.md:15 - a later plan closed with noNewRed true and one inherited red
> packages/run-supervisor/rust/tests/head_request.rs:974 - settled_ticket has the 20 s bound named in the optional note

Source: p-y6vb27xlj4

discussion: settled

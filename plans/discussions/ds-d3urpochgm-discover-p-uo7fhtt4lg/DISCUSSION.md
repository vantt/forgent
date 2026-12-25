---
id: ds-d3urpochgm
title: "Discovery: The planner head cannot record plan defects: fgos metrics record is not in its grant, though the validating skill requires it"
status: settled
source:
  - p-uo7fhtt4lg
created: 2026-12-24
case: wf-run-1798146135724-2b5d2499
---

# Discovery: The planner head cannot record plan defects: fgos metrics record is not in its grant, though the validating skill requires it

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Take the first Done-when option: a planner 'metrics record' row, plus a per-persona kind limit in the head relay (planner: exactly fgos.plan.defect.found; supervisor and secretary: fgos.coordination.* as now). The hand-over option is not code-free either, because the relay refuses any non-coordination kind from every confined head. The grant widens a trust boundary, so the plan must put it to the owner before ready. One Done-when clause needs rewording: the kind travels on stdin, not argv, so can-i cannot answer deny per kind; the relay's kind-not-allowed refusal and its test prove that half.

## 4. Quyết định đã chốt

**D1**

> Grant the planner rather than hand defects to another persona (discovery recommendation, pending the owner's approval of the new grant at plan approval).

**D2**

> Enforce the kind limit in head_relay.rs metrics_record by caller persona; the permission table's args limits match flags only.

**D3**

> Prove 'another kind is denied' with a relay refusal test, not with fgos can-i.

## Hand-off

**Outcome (the item as written)**

> The planner head cannot record plan defects: fgos metrics record is not in its grant, though the validating skill requires it
> 
> 
> # Why
> 
> fgos-coding-validating Step 4 tells the validator to record each plan defect with fgos metrics record (kind fgos.plan.defect.found, read by driving measure 5). A planner head that validates its own plan is refused: "metrics record is not in the grant of head:planner-... (planner) [verb-not-granted]" (2026-12-20, plan 261220-0011-head-grants-and-confinement-gaps; five defects went unrecorded and sit only in its validation report). In packages/session-host/contracts/head-permissions.v1.json only the lead and the supervisor hold a metrics record row. Widening a grant is a trust boundary and needs an answered owner question.
> 
> # Done when
> 
> Either the planner persona holds a metrics record row limited to the kind fgos.plan.defect.found (an args or input limit the forwarder enforces), with a permissions test and fgos can-i for the planner answering allow for it and deny for another kind; or the validating skill names the persona that records defects and how the planner hands them over. Skill and permission table agree.
> 
> # Notes
> 
> Found by the planner head p-hfcsr32zyt; friction signature verb-not-granted, ref backlog:p-hfcsr32zyt. Same family as the rows grouped under p-hfcsr32zyt. The metrics record row today is policy node (head relay), so a limit on the event kind is checked in the relay, not by the argv table alone.

**Verify command**

> cargo test -p fgos-run-supervisor --test head_request && cargo test -p fgos-session-host --test permissions

**Evidence**

> packages/session-host/contracts/head-permissions.v1.json:77-88 - the planner persona has no 'metrics record' row
> packages/session-host/contracts/head-permissions.v1.json:147 - the only 'metrics record' row is the supervisor's (secretary inherits it); the lead (55-76) has none, contrary to the item text
> packages/run-supervisor/rust/src/head_relay.rs:302 - metrics_record is called without the caller
> packages/run-supervisor/rust/src/head_relay.rs:1043-1071 - any kind outside fgos.coordination.* refuses the whole call with kind-not-allowed, for every persona
> packages/session-host/contracts/head-permissions.v1.json:9 - args limits apply to flag values
> apps/fgos/src/wiring/supervision.rs:7815-7819 - a confined metrics record sends its records from stdin
> packages/run-supervisor/contracts/head-request.v1.json:35-39 - can-i takes an argv only
> domains/coding/skills/fgos-coding-validating/SKILL.md:90-105 - one fgos.plan.defect.found record per defect, fail-open
> domains/coding/observe/kinds/coding.json:12 - fgos.plan.defect.found is declared by the coding domain
> plans/261220-0011-head-grants-and-confinement-gaps/reports/validator-261220-0037-plan-validation.md:75 - the refusal as observed

Source: p-uo7fhtt4lg

discussion: settled

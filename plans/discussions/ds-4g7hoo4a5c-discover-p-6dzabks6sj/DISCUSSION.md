---
id: ds-4g7hoo4a5c
title: "Discovery: Live proof: phase time rows after five plans close on the activated release"
status: settled
source:
  - p-6dzabks6sj
created: 2026-12-25
case: wf-run-1798162432341-17dad4c6
---

# Discovery: Live proof: phase time rows after five plans close on the activated release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item is a live proof with no code change, to be read as criterion 8 of the plan states it. After five plans that recorded phase facts reach done on a release carrying 40aae5280e, each needs a phase-time row per phase (not insufficient), a plan-owner-wait row only if it asked a question, and an m2-worker-time row only if it ran a unit; then the result is noted on p-jt5odgcguq. Waiting for the release and the five plans is a run-time precondition.

## 4. Quyết định đã chốt

**D1**

> Read the done-when as criterion 8 of the plan: plan-owner-wait and m2-worker-time rows are conditional, and their absence is not a failure when the plan asked no question or ran no unit.

**D2**

> Count only plans whose leads recorded phase status running and done; earlier plans without phase facts are not backfilled.

## Hand-off

**Outcome (the item as written)**

> Live proof: phase time rows after five plans close on the activated release
> 
> 
> # Why
> 
> Plan 261218-1500-phase-time-from-work-item-phase-facts landed (40aae5280e). Its criterion 8 is provable only on an activated release: plan-owner-wait, phase-time and m2-worker-time rows must read real phase status facts.
> 
> # Done when
> 
> After a release carrying 40aae5280e activates and five plans reach done, the lead confirms plan-owner-wait, phase-time and m2-worker-time answer measured rows (not insufficient) for those plans, and notes the result on p-jt5odgcguq.
> 
> # Notes
> 
> Owner: lead. Source: plans/261218-1500-phase-time-from-work-item-phase-facts/reports/lead-261218-1756-closing-report.md.

**Verify command**

> fgos metrics query --def domains/coding/observe/definitions --json

**Evidence**

> plans/261218-1500-phase-time-from-work-item-phase-facts/plan.md:116-119 - criterion 8 [live-proof: lead] gives the condition for each of the three rows and says it is the backlog row's done-when
> plans/261218-1500-phase-time-from-work-item-phase-facts/reports/lead-261218-1756-closing-report.md - Follow-ups: criterion 8 is owned by the lead and the result is noted on p-jt5odgcguq
> domains/coding/observe/definitions/phase-time.query.json:1 - minSample 2; a phase with only one of the running and done facts is insufficient
> domains/coding/observe/definitions/m2-worker-time.query.json:1 - a plan whose phases ran inline has no row
> plugins/fgOS/skills/fgos-workflow/references/leading-a-plan.md:75-78 - the lead records running at a phase's start and done at its end

Source: p-6dzabks6sj

discussion: settled

---
id: ds-m6ifrbhvxp
title: "Discovery: Where \"a team under a lead per task type\" was settled is not found; today a lead leads one plan, not one task type (workflow, priority medium; source: the workflow-engine discussion's open point, owner via Miu, 2026-11-21)"
status: open
source:
  - p-zhjqb4sxfk
created: 2026-12-24
case: wf-run-1798137114059-485d42bf
---

# Discovery: Where "a team under a lead per task type" was settled is not found; today a lead leads one plan, not one task type (workflow, priority medium; source: the workflow-engine discussion's open point, owner via Miu, 2026-11-21)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No record found in the current docs, plans and discussions (including the relocated retired decision records) states that each task type has its own team under a lead. Three nearby rulings exist. D-ADR0032 (multi-role team harness, 2026-08-15) makes a role a property of each item, not a team seat, with no roster file. D15 (team work inside a stage is a chain of synchronous calls from one main holder) names no lead. The owner's 2026-11-22 round in the owner-communication discussion says there are no standing area owners and work is done by starting a team whose setup fits the task. Commit-message and deleted-text history could not be searched: git log search commands were not permitted in this session.

**Open: the missing point**

> Owner decision, to be recorded in the workflow spec's decision history. A (recommended): there is no standing team per task type; the workflow fits the task, bind() fills its seats per task, and a lead leads one plan. This records today's behaviour and costs one history entry. B: each task type has a named team under a lead; this is a new rule that today's lead persona does not implement, and any mechanism for it needs its own row. Also open within that answer: whether D-ADR0032 together with the 2026-11-22 owner statement counts as the earlier discussion the item asks for.

**Evidence**

> plans/backlog/p-zhjqb4sxfk-where-a-team-under-a-lead-per-task-type-was.md:14 - the item reports persona, skills and workflow as settled, and no decision for one team under a lead per task type
> plans/discussions/ds-chw4flstve-workflow-engine/DISCUSSION.md:102 - the point is recorded as 'not found yet; ask the owner for the earlier discussion'
> core/agents/lead.yaml:3 - the lead persona leads one plan's execution
> docs/platform/supervision/spec.md:6 - supervision is defined with one lead per plan
> docs/platform/work-state/decisions/retired-decision-history.md:797 - D-ADR0032 (multi-role team harness) is the earlier team design
> docs/platform/work-state/decisions/retired-decision-history.md:904 - in D-ADR0032 a role is a property of each item, not a team seat
> docs/platform/work-state/decisions/retired-decision-history.md:974 - team overlay on a domain (two teams of one domain with different shapes) was deliberately not built
> plans/discussions/ds-kgfuqa23hi-core-foundation-domain-boundary/DISCUSSION.md:459 - D15: team work in a stage is synchronous calls from one main holder to several personas
> plans/discussions/ds-cfsfcbknl6-owner-communication/DISCUSSION.md:58 - owner, round 8: no standing area owners; start the team whose setup fits the task
> docs/platform/workflow/spec.md:790 - the decision history section where an owner ruling would be recorded

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Where "a team under a lead per task type" was settled is not found; today a lead leads one plan, not one task type (workflow, priority medium; source: the workflow-engine discussion's open point, owner via Miu, 2026-11-21)
> 
> 
> # Why
> 
> The owner's understanding is that a task type such as code-implement or bug-fix is carried out by a team that a lead manages, with a persona, skills and a workflow. The scan confirmed persona, skills and workflow as settled (D-ADR0070 (a workflow is a guide plus a case ledger, soft inside and hard outside), D-ADR0072 (who sits a seat is chosen only by bind()), D-ADR0073 (the workflow, case, unit, pattern and run vocabulary) and D-ADR0076 (Work is the surface)), but found no decision for "one team under a lead per task type": `core/agents/lead.yaml` leads one plan, and docs/platform/workflow/spec.md §7.8 has a conductor case driven by `fgos-cook`. See docs/discussions/workflow-engine/DISCUSSION.md §3.
> 
> # Done when
> 
> Either the earlier discussion or decision is found and cited in that discussion, or the owner settles it and the decision goes into the workflow spec's decision history. No mechanism is built under this row.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Owner decision, to be recorded in the workflow spec's decision history. A (recommended): there is no standing team per task type; the workflow fits the task, bind() fills its seats per task, and a lead leads one plan. This records today's behaviour and costs one history entry. B: each task type has a named team under a lead; this is a new rule that today's lead persona does not implement, and any mechanism for it needs its own row. Also open within that answer: whether D-ADR0032 together with the 2026-11-22 owner statement counts as the earlier discussion the item asks for.

Source: p-zhjqb4sxfk

---
id: p-efs4d6tw4k
title: Land a plan-only change without the plan-status check refusing ak-plan's pending status
status: done
statusC: done
priority: P2
area: git
workType: task
source:
  - discussion:ds-2wtoh47ykq
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-vw7q@fg-server
---

# Why

On 2026-12-15 a land carrying only plan files still ran the plan-status check. ak-plan writes `status: pending` in plan.md frontmatter, fgOS does not accept that value, and the land was refused; the agent fixed the status by hand. Every plan written by ak-plan meets this on its first land. Recorded as friction class land-plan-status-rejects-ak-plan-pending (subject backlog:land-plan-only-status-check).

# Done when

A plan written by ak-plan (status: pending) lands through `fgos land` without a hand edit: either the status check maps ak-plan's statuses onto fgOS's, or it names the accepted values and the fix in its refusal. A test owns the behaviour.

# Notes

Check first where the plan-status check lives in the land gates and which statuses ak-plan writes (pending, in-progress, completed).

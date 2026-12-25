---
id: p-5mfynqn7sy
title: The work-state spec's transition table omits the plan-closed way to done
status: proposed
area: work-state
workType: task
created: 2026-12-24
createdBy: shaper:fgos-vxb4@fg-server
---

# Why

docs/platform/work-state/spec.md section Transition table lists backlog -> todo, wontfix and todo without done, while packages/work-item/contracts/work-item-vocabulary.v2.json has backlog -> done and todo -> done under the condition plan-closed, and the same spec records that decision under '2026-12-15: a row goes to done only under plan-closed'. A reader of the table concludes that a row can never go from backlog to done.

# Done when

The table in docs/platform/work-state/spec.md lists every transition and condition of work-item-vocabulary.v2.json, including backlog -> done and todo -> done under plan-closed.

# Notes

Found while shaping discussion ds-qnop6dswnm on 2026-12-25. Documentation only.

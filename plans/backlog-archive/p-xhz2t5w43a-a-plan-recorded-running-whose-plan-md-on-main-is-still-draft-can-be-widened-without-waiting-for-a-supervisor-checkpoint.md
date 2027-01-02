---
id: p-xhz2t5w43a
title: A plan recorded running whose plan.md on main is still draft can be widened without waiting for a supervisor checkpoint
status: done
statusC: done
area: work-item
workType: task
created: 2026-12-27
createdBy: agent:claude-onxd@fg-server2
---

# Why

On 2026-12-26 about 20:42, supervisor widen was refused plan-not-widenable for plan 261226-1756 because plan.md on main still said draft while the record said running. Phase 2 waited on a backlog checkpoint from the supervisor queue until the plan was stopped at 21:07.

# Done when

Widen judges by the recorded status, or the render it needs is landed by the step that sets the plan running.

# Notes

Related: p-zw7wpf3wxo, where a checkpoint holds a valid widen for the same split between record and render.

---
id: p-qofizegss3
title: Orchestration of running agents becomes a pack of its own, apart from core and from the portfolio pack
status: proposed
area: supervision
workType: task
dependsOn:
  - p-mekssqwdnq
discoveredFrom: p-p2fgejsyoe
created: 2026-12-24
createdBy: shaper:fgos-oucg@fg-server2
---

# Why

On 2026-12-24 the owner said orchestration should be a pack of its own, while shaping where work management belongs (ds-zbaxjxckhe). Supervision today mixes two jobs in one core component: which work is next (going to the portfolio pack) and who runs it, whether the machine has room, waking and watching heads, and the event queue.

# Done when

A settled discussion says what orchestration owns and what stays in core, how it asks the portfolio pack for the next work without either pack importing the other, and whether the keeper and the watcher can run as pack code. The delivery that follows moves it and deletes the old path.

# Notes

Direction from the owner, not yet analysed. It comes after the work-item and ordering move, which removes the portfolio half of packages/supervision first. Files that look like the orchestration side: wake.rs, watcher.rs, keep.rs, keeper.rs, queue.rs.

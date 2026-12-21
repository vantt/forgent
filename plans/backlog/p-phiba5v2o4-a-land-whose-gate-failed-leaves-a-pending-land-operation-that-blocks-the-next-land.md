---
id: p-phiba5v2o4
title: A land whose gate failed leaves a pending Land operation that blocks the next land
status: proposed
priority: P1
area: git
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

Seen 2026-12-09 14:13: after a failed gate the pending Land operation keeps a dead writer, and the next land is refused 'fast-forward main: resource-recovery-required' until someone runs fgos git recover by hand (recover freed land-3030192-1796800371202485387-11). Related: p-fkbm6ao62y (six pending operations with dead writers).

# Done when

A failed land releases its own operation, or the next land recovers a dead writer's operation itself.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).

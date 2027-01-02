---
id: p-6l2wynngvu
title: Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission
status: done
statusC: done
priority: P1
area: supervision
workType: task
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-20
createdBy: shaper:fgos-e4me@fg-server
---

# Why

Owner 2026-12-20 (ds-paus4buons round 15): choosing the next item is tied to which machine does it and which machine is preferred, across every phase from planner to execution and after. Today placement is only the plan-level host field, set first-come at admission (supervision spec, Placement, ds-izibwo45vm); shapers and planners start wherever the start runs, no per-machine key decides placement, and a plan can be stranded on another machine (p-7lyi4alivn, p-fexngskgm4).

# Done when

A settled discussion states how an item gets its machine (preference, capacity, affinity to earlier phases), when it may move, and how the pull order uses it, and a plan built from it is done.

# Notes

Prior art: ds-izibwo45vm-plan-claim-who-and-where; supervision spec Placement section; owner order 2026-12-07 split plans across the two machines. Related: ds-sknrxghtdg (value order), p-kvqp2ih4mf (capacity gate).

Seen 2026-12-24: both machines ran discovery for p-5tprbf4be4 at the same time and each landed a settled discussion (ds-ijsog53bhr as 8681d2d1ca, ds-3kdhsjis37 as 5106e4704b). Discovery takes no claim on the item, so one of the two runs was wasted and the row could have got two planners.

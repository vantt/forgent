---
id: p-lfvyehvvx7
title: "Rename the upper supervisor layer to orchestration and clear the name clashes: two supervisor components and three gates"
status: proposed
priority: P2
area: supervision
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-01
createdBy: secretary:fgos-25mg@fg-server2
---

# Why

Owner asked in the chat of shaper ds-sk6z2kthec on 2026-12-01. Two things are called supervisor (component supervision with the LLM supervisor head at layer 8, and run-supervisor at layer 4) and three are called gate (launch gate, land gates, release gate). Also the component-boundary row of supervision claims a plan lane pool although the seat and gate pools live in run-supervisor lanes.rs.

# Done when

The upper layer is named orchestration, each remaining name (supervisor, gate) means one thing, and the component-boundary row states where the lane pools live. Callers move and the old names are removed in the same change.

# Notes

Size seen by the shaper: fgos supervisor in about 200 files, head:supervisor role ids in about 100 files plus recorded events, so the old role ids in events need a decision. Facts: round 5 of plans/discussions/ds-sk6z2kthec. Needs a shaper before a plan.

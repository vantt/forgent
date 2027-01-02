---
id: p-45ponmeoc5
title: "A backlog row whose ceiling is discover or shape is never discovered: the allocator asks for a ceiling of plan before any preparation"
status: proposed
area: supervision
workType: bug
created: 2027-01-02
createdBy: lead:fgos-267p@fg-server2
---

# Why

The ceiling says how far the system may take a row by itself, and discover and shape are values the door accepts. The allocator marks a row approved for preparation only when its ceiling reaches plan (apps/fgos/src/wiring/allocator/items.rs, fn item: the stage asked is pull_order::PLAN unless a plan is ready or running), so such a row stays on the board as coding/discover held by not-approved. Seen live on 2027-01-02 in rehearsal stage 4: p-dywwxwbbxj with ceiling discover did not start in 30 minutes while both machines published a free worker room. An owner who wants only a discovery has to allow planning too.

# Done when

A row with ceiling discover gets its discovery and nothing later; a row with ceiling shape gets discovery and shaping and no planner; or the door refuses these two values and says why. A core test covers each ceiling against each phase.

# Notes

Related: the allocator criterion 8 measurement (p-wxkooa4iwr) depends on rows that may be discovered.

---
id: p-xnycgqbmkn
title: Triage the 298 open frozen Work items through the new item store (reopens p-jxwb7vi6a3)
status: delivered
statusC: delivered
priority: P2
area: work-state
created: 2026-12-01
createdBy: supervisor:fgos-tpsa@fg-server2
---

# Why

Backlog row p-jxwb7vi6a3 (triage the open Work items) shows done, but its Done-when (an owner-approved list) was never met: commit 3d31ef9a5d flipped it in a batch. The backlog-to-ready discussion (ds-3in4yb5thk) settled that a done row stays done and a reopen is a new row linked to it. The frozen Work store holds 298 open items (todo 166, blocked 114, doing 10, awaiting-approval 4, other 4) that nobody has triaged.

# Done when

The 298 open frozen Work items are imported once into the new item store as parked, each tagged with its origin and old tsk- id; an agent has triaged them through the normal pull, closing the clearly obsolete with a reason; the uncertain ones have reached the owner as one list and been answered.

# Notes

Reopens p-jxwb7vi6a3 (a done row stays done; the reopen is this new linked row). Scope set by the owner's decision on importing the frozen items in plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md (section 3 row 47, Q-C answer A, 2026-12-01). Depends on the new item store that the same discussion decided to build existing. Handed over by supervision event 796dac21ab7f3a33.

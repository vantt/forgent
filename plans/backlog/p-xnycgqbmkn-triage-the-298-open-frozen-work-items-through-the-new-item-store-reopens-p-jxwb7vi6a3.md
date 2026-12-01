---
id: p-xnycgqbmkn
title: Triage the 298 open frozen Work items through the new item store (reopens p-jxwb7vi6a3)
status: proposed
priority: P2
area: work
created: 2026-12-01
createdBy: supervisor:fgos-tpsa@fg-server2
---

# Why

Backlog row p-jxwb7vi6a3 (triage the open Work items) shows done, but its Done-when (an owner-approved list) was never met: commit 3d31ef9a5d flipped it in a batch. Per D16 of ds-3in4yb5thk a done row stays done and the reopen is a new row linked to it. The frozen Work store holds 298 open items (todo 166, blocked 114, doing 10, awaiting-approval 4, other 4) that nobody has triaged.

# Done when

The 298 open frozen Work items are imported once into the new item store as parked, each tagged with its origin and old tsk- id; an agent has triaged them through the normal pull, closing the clearly obsolete with a reason; the uncertain ones have reached the owner as one list and been answered.

# Notes

Reopens p-jxwb7vi6a3 (D16). Scope set by owner decision D25 in plans/discussions/ds-3in4yb5thk-backlog-to-ready-pipeline/DISCUSSION.md (section 3 row 47, Q-C answer A, 2026-12-01). Depends on the new item store of D24 existing. Handed over by supervision event 796dac21ab7f3a33.

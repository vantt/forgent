---
id: p-xhjljneehs
title: Opening a discussion puts its scaffold on main after the discussion branch was cut, so the shaper's land ends in an add/add conflict
status: done
statusC: done
area: session-host
workType: task
source:
  - discussion:ds-67wbywrx4h
mergedInto: p-d755jkcoyt
created: 2026-12-26
createdBy: supervisor:fgos-m5wy@fg-server2
---

# Why

Seen twice on 2026-12-26. ds-ss7bbd5ati-discovery-start-review: checkpoint 92561914e8 put the empty DISCUSSION.md on main after branch discussion/ds-ss7bbd5ati-discovery-start-review forked, and the land ended land-conflict-aborted (ticket c-62723-1798254655544). ds-oeexio66vo-shared-state-fast-front hit the same conflict. Both sides add the same path with no common version, and a confined shaper cannot merge main into its branch (p-ek72npfrkg), so a finished discussion waits for someone to work out a way round.

# Done when

A discussion opened through the normal door and shaped on its own branch lands that branch the first time without an add/add conflict on its DISCUSSION.md, whether or not a checkpoint landed the scaffold after the branch was cut. A test opens a discussion, lands the scaffold after the branch forks, and lands the branch.

# Notes

Workaround used by the shaper of ds-oeexio66vo: commit 447cc4e59e makes the branch file identical to the scaffold on main, a second commit (8fcfc30609) puts the full text back, and both land. Possible fixes named by that shaper: cut the branch after the scaffold is on main, or write the scaffold only on the branch. Related: p-ek72npfrkg. The cause was read from the commits, not reproduced.

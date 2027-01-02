---
id: p-v4olutvemr
title: A lead cannot resume a unit that stopped with an open merge, only throw the merge away
status: proposed
area: runner
workType: bug
created: 2027-01-02
createdBy: lead:fgos-aoop@fg-server
---

# Why

When a `fgos run --sync` unit stops with its merge still open, the lead's only way on is `fgos run --resume <unit> --abort-sync`, which drops the finished conflict resolution. Seen on 2027-01-02 (c-97665 of plan 261231-1228-backlog-view-off-main): a good resolution was refused entry-milestone-stale because the merge itself brought a changed plan.md, and the work had to be done again.

# Done when

After a fresh plan check a lead can continue the same open merge from its head, and a test proves it.

# Notes

Workaround used: merge in two steps, first up to just before the commit that changes plan.md, then the rest.

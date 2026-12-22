---
id: p-zt47xirie7
title: A full plan can be written for a row a live fast-lane plan already cites, so one of the two is withdrawn after a render, an admission and sometimes a lead
status: wontfix
statusC: dropped
priority: P2
area: supervision
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-dcf7@fg-server2
---

# Why

Coach report plans/reports/coach-261221-1327-question-origin-and-fast-lane-withdrawals.md, Problem 1: 9 of 22 lane:fast plans are withdrawn, and in 3 of them a full plan landed the same row 13, 28 and 38 minutes later. fast_lane.rs:82-97 refuses row-already-planned in one direction only; landing a full plan never checks for a live fast plan on the same row.

# Done when

Landing or admitting a plan whose source row a non-withdrawn plan of the other lane already cites is refused or resolved through one named predicate, and an owning test proves it.

# Notes

Coordination-help f742030a435f37d7 (coach finding). Reuse the existing row-already-planned predicate; do not add a second one. Priority P2 is a placeholder the door requires; ranking is the secretary's.

---
id: p-b3a3msvbcc
title: Landing a full plan for a row does not withdraw or refuse that row's open fast-lane plan
status: proposed
area: supervision
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-exd6@fg-server
---

# Why

Coach report plans/reports/coach-261221-1327-question-origin-and-fast-lane-withdrawals.md, problem 1: 9 of 22 lane:fast plans were withdrawn; in 3 of 9 a later full plan delivered the same row 13, 28 and 38 minutes later, after a render, an admission and once a started lead were spent on the losing side.

# Done when

Landing or readying a plan that cites a row already cited by a non-withdrawn plan (fast or full) is refused or resolved through the same row-already-planned predicate the fast lane uses, with one test per direction.

# Notes

Predicate: packages/supervision/rust/src/fast_lane.rs:82-97 (row-already-planned). Supervisor event f742030a435f37d7.

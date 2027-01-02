---
id: p-g7wnbewlde
title: While every head start fails, each keeper run claims one more discussion and no head exists for any of them
status: done
statusC: done
area: supervision
workType: task
created: 2027-01-01
createdBy: lead:fgos-4wll@fg-server2
---

# Why

Rehearsal stage 1, run 3 of plan 261226-1826-allocator-ledger-and-board (2027-01-01) ran on a machine where no head can start. Each keeper run took one more planner claim on origin. Six planner entries stood as running with no head behind any of them, above the planner cap of 2, because that cap counts live or starting planners. The release before the allocator claims at the same pace once it reaches the planners. On a real machine with a broken terminal host, the claims would keep growing and keep other machines off those discussions.

# Done when

A claim taken for a start that then fails is given back, or counts toward the cap, so repeated failing starts never hold more claims than the cap allows. A test with a start that always fails shows it over more runs than the cap.

# Notes

Measured in that plan's reports/rehearsal-270101-0941-stage-1-run-3-result.md. Not tested with a live head. Related: p-c7gfuefuoj, one failed lead start ends the whole keeper pass.

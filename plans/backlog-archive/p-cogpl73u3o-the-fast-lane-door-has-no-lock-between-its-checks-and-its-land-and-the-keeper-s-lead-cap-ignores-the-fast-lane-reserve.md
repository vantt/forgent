---
id: p-cogpl73u3o
title: The fast-lane door has no lock between its checks and its land, and the keeper's lead cap ignores the fast-lane reserve
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-4wrkklzve5
created: 2026-12-16
createdBy: lead:fgos-fe6h@fg-server2
---

# Why

A review of the landed fast-lane code (plan 261213-0816-fast-lane-and-unblocking, 2026-12-16) read three gaps; none was reproduced. 1) apps/fgos/src/wiring/supervision.rs about lines 5226-5390: supervisor fast-lane checks row-already-planned and the free slot, then waits for the merge slot and does not check again, so two calls for one row can write two plans and two rows can take the one reserved slot. 2) Same function about lines 5373-5375: plan.md lands as running before the record is set ready; if that write fails the plan stays running with no claim and no lead, holds the slot, and a retry is refused row-already-planned. 3) About lines 3685-3698, and standing_order_source.rs about 251-253: the keeper compares the raw lead load, fast plans included, with maxLeads, so a running fast plan can hold the restart of a dead normal lead as lead-cap.

# Done when

Two concurrent supervisor fast-lane calls for one row leave one plan; a failure after the land leaves a plan that a retry or the supervisor can start; a running fast plan inside its reserve does not hold a normal lead's restart. Each has a test.

# Notes

Confirm each by a failing test first. Outside the acceptance criteria of the plan that found them.

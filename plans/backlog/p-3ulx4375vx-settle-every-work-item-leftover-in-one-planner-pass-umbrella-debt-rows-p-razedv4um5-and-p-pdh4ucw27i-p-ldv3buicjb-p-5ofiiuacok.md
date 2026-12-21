---
id: p-3ulx4375vx
title: "Settle every work-item leftover in one planner pass (umbrella: debt rows p-razedv4um5 and p-pdh4ucw27i, p-ldv3buicjb, p-5ofiiuacok)"
status: proposed
priority: P2
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-14
createdBy: secretary:fgos-qbbo@fg-server2
---

# Why

Plan 261125-2137 left several work-item leftovers as separate rows; owner order 2026-12-14 asks one planner to settle them together instead of one plan per row.

# Done when

Every linked leftover row is either delivered with evidence or recorded as named debt with an owner, and the planner's plan is done.

# Notes

Links: p-razedv4um5 (query speed over 100 ms), p-pdh4ucw27i (main traffic under 10% plans-only commits, earliest 2026-12-21), p-ldv3buicjb (kept open by owner), p-5ofiiuacok. Also check that knowledge-registry, porting and porting-store each have an owning component-authority row.

---
id: p-onhoywwudh
title: A plan close marks only its own source rows done, and the plan contract check runs against the rows it changes
status: proposed
priority: P2
area: supervision
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-jsqr@fg-server2
---

# Why

Commit 09dd1d5a84 (close of the land-gate restore plan) set backlog row p-m6gudauaug to done, though that row is the source of plan 261209-1119, which never ran. The plan contract check then failed on main for every merge commit (refused domain-agnostic-item-component phase 3, unit-run-1796853537789-adccffb1) until the supervisor reopened the row at 6c9082089e.

# Done when

- A plan close that sets a backlog row done refuses when the row is not in that plan's source list.
- The land gate refuses a paths land that leaves another ready or running plan failing the plan contract check, naming the plan.

# Notes

Seen 2026-12-10 by supervisor-forgent; queue event 6d3c16f073288875.

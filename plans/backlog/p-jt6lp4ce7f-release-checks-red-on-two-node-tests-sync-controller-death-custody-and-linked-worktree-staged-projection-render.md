---
id: p-jt6lp4ce7f
title: "Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render"
status: proposed
priority: P1
area: release
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-7v3k@fg-server2
---

# Why

fgos release run (ticket c-1713439-1797695153911, 2026-12-19) answered checks-failed: the node suite failed "sync: controller death retains custody and recovers immutable commit without replay" and "in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy". Releasing has stopped until trunk is green again.

# Done when

Both tests pass on main under fgos coding test run --only node, and fgos release run gets past its checks.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1713439-1797695153911.log. Raised as coordination-help 1eeff681215fd060.

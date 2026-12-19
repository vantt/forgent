---
id: p-mk7pfsbpzs
title: "Release check red: linked-worktree staged projection test fails"
status: wontfix
statusC: dropped
priority: P1
area: release
workType: task
mergedInto: p-jt6lp4ce7f
created: 2026-12-19
createdBy: supervisor:fgos-dutw@fg-server2
---

# Why

Release ticket c-2618879-1797696416447 (2026-12-19) stopped at checks-failed: the node test "in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy" failed, so no release can ship until it is green or owned.

# Done when

That test passes on main under fgos coding test run --only node, and a release run passes its checks.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-2618879-1797696416447.log. Raised as help event ca48d56b98e70fd3.

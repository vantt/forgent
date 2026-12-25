---
id: p-6hf2iirsx5
title: "Release check red: linked-worktree staged projection test"
status: done
statusC: done
priority: P2
area: release
workType: task
mergedInto: p-jt6lp4ce7f
created: 2026-12-19
createdBy: supervisor:fgos-5na3@fg-server2
---

# Why

Release c-684306-1797699896355 (2026-12-19 17:07Z) ended checks-failed on one node test: in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy. Releasing is stopped until it is green or owned.

# Done when

fgos coding test run --only node passes that test on main and fgos release run answers released or nothing-new.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-684306-1797699896355.log. Help event 7d38f5b4145b8363.

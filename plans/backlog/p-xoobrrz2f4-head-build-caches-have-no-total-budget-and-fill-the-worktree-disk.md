---
id: p-xoobrrz2f4
title: Head build caches have no total budget and fill the worktree disk
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

On 2026-12-24 the targets folder held 207 GB in about 60 directories: the reap keeps every head directory built within cleanup.ttlDays (5) and the budget is per directory, so nothing bounds the sum.

# Done when

The kept head build caches have a bound on their total size that holds on a day with many heads.

# Notes

Owner question of 2026-12-24 about lowering cleanup.ttlDays is open.

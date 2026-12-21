---
id: p-e3arjew7jh
title: A unit's --sync refresh fails when the trunk changed a file the worktree hides with skip-worktree and modified or deleted locally
status: proposed
priority: P2
area: runner
workType: task
discoveredFrom: p-6xr2muqc7f
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-19
createdBy: lead:fgos-635k@fg-server2
---

# Why

Plan 261217-2011-macos-node-suite-portable cannot refresh its plan worktree for land: .fgos/instructions/effective/rules.json (modified locally) and .fgos/config.yaml (deleted locally) carry skip-worktree, main changed both, so git refuses the merge. Neither the lead nor the supervisor sandbox can write that worktree's git index, so the only route today is the owner running git update-index by hand (q-2rr2cdk4og defaulted to waiting).

# Done when

A --sync run (or the land door's refresh) on a linked worktree whose skip-worktree files the trunk changed clears the flag and takes the trunk's version of those generated or config files before merging, with an owning test; the macOS node-suite plan's refresh then succeeds without an owner command.

# Notes

Related done rows: p-z5swnbvzm2 (sync kept a stale skip-worktree config.yaml), p-imgwkzc7zs (land restores tracked .fgos). Worktree: /home/vantt/projects/forgent-worktrees/261217-2011-macos-node-suite-portable-plan.

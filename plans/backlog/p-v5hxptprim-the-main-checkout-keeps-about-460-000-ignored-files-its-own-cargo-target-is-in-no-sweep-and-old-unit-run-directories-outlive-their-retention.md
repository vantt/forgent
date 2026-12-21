---
id: p-v5hxptprim
title: "The main checkout keeps about 460,000 ignored files: its own Cargo target is in no sweep, and old unit run directories outlive their retention"
status: proposed
priority: P1
area: packaging-distribution
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-15
createdBy: planner:fgos-hd5p@fg-server2
---

# Why

Measured 2026-12-15 in the main checkout: 463,255 ignored files. Compiler output is about half of the path bytes: the land, release and seat targets under .fgos/runtime (about 90,000 files) and the checkout's own Cargo target directory (about 88,000 files). Unit run directories under .fgos/assignments hold about 210,000 files in 5,588 runs, with 505 runs touched in the last 24 hours. The size made lands fail with git-output-limit (p-w5meuxhkgy); plan 261215-1038-land-ignored-collision-bounded removes that dependency, but the files keep growing and cost disk, inodes and every tool that walks the tree.

# Done when

Every directory that holds compiler output in the main checkout has a named owner and a budget or a reaper, including the checkout's own Cargo target. Compiler output is not kept inside a unit run directory. The reason each unit run older than cleanup.runRetentionDays is still kept is known and either intended or fixed. The ignored file count is measured again and has dropped, with no run that a tracked plan cites removed.

# Notes

Facts: (1) run_targets and trim_land_target in apps/fgos/src/wiring/worktree.rs name only the land, release, seat, head and lane targets, never the main checkout's own one. (2) Its mutation-checkout subdirectory (28,023 files) has no reference left in tracked .mjs, .rs or .json files since commit d8743b4e8a moved mutation runs elsewhere, so it is a leftover. (3) 2,051 of 5,588 run directories have a modification time older than the 14-day default; the cause is not known: cited by a plan, not settled, or the sweep not running. (4) One run, unit-run-1795055277552-a85436e8, holds 8,768 compiler files in its outbox and is 26 days old. Budgets are in GiB, so they do not bound the number of files. Delete nothing by hand (rule destructive-cleanup).

---
id: p-rx55njw5fq
title: A test run writes git state into the real main checkout
status: done
priority: P1
area: git
created: 2026-12-01
createdBy: supervisor:fgos-7gaa@fg-server2
---

# Why

On 2026-12-01 the main checkout /home/vantt/projects/forgent was found with core.bare=true in .git/config, and with a worktree registration 'linked' whose gitdir pointed into a deleted test tmp dir (/tmp/r/fgos-tp-*/fgos-commit-death-*/linked). Both blocked every land (worktree-registration-uncertain; git status fails 'must be run in a work tree'). Both point at a test fixture running git against the real repo, likely through an inherited GIT_DIR or GIT_WORK_TREE.

# Done when

The test harness strips GIT_DIR, GIT_WORK_TREE and related GIT_* variables (or asserts they are unset) before any fixture runs git, and a test proves a fixture git command cannot change the real repo's config or worktree registry.

# Notes

Evidence: supervision help event 0be486d181bcf95e (plan 261201-1203, p04 land refused); lead of plan 261127-1247 reported the bare checkout. Cause is unproven: find which test sets core.bare or adds a worktree named 'linked' (fgos-commit-death fixture) before fixing.

Done by plan 261203-0800-tier-2-git-terminal-rotation-one-door phase 6, landed at 8ed3ef71c0 (2026-12-03).

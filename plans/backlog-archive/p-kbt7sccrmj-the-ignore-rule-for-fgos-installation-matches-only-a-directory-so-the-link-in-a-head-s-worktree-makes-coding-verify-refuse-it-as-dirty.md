---
id: p-kbt7sccrmj
title: The ignore rule for .fgos/installation matches only a directory, so the link in a head's worktree makes coding verify refuse it as dirty
status: done
statusC: done
area: coding
workType: task
created: 2026-12-26
createdBy: supervisor:fgos-m5wy@fg-server2
---

# Why

Session start puts a symbolic link .fgos/installation in the worktree of a lead or shaper. Line 45 of .gitignore reads `.fgos/installation/`, and a pattern with a trailing slash does not match a symbolic link, so git status lists the link as untracked. Since the release of 2026-12-26 15:04 coding verify is the one command before a land, and it refuses such a worktree verify-tree-dirty. On 2026-12-26 the lead of 261226-1418-fast-p-fxdafj2z5u met it after its ticket had waited 22 minutes; the plan worktree of 261226-1233-drop-declared-files-from-land-and-sync carries the same link. A confined lead cannot remove the link.

# Done when

In a worktree that holds only the .fgos/installation link beyond its commit, git status is empty and fgos coding verify does not answer verify-tree-dirty. In the main checkout the directory .fgos/installation stays ignored. Any other untracked file still makes the tree dirty.

# Notes

Checked in a scratch repository: `.fgos/installation/` leaves the link untracked, `.fgos/installation` ignores it. One line of .gitignore. The other half of p-kwtsasz3py (a stale origin/main) is not part of this row. The refusal comes from domains/coding/rust/src/verify.rs:272.

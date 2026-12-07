---
id: p-z5swnbvzm2
title: A unit's --sync merge keeps the worktree's stale skip-worktree .fgos/config.yaml and silently reverts the trunk's change to it
status: done
priority: P1
area: runner
created: 2026-12-01
createdBy: lead:fgos-szyl@fg-server2
---

# Why

On 2026-12-02 `fgos run --sync main` in worktree 261201-1240-land-judges-only-what-it-writes-p04 made merge commit 2288e41f11 (parents 411b3fcb33, e113b0cc8a; merge base bffa6c83a7). Only the trunk changed .fgos/config.yaml after the base (land.regenerate patch, 1a782c9274), yet the merge tree kept the branch's old config.yaml, which is skip-worktree in worker worktrees. A branch built on that merge carries a revert of the trunk's config; the land door caught it as land-outside-footprint on .fgos/config.yaml (ticket c-19963-1796157089358), but a footprint that named the file would have landed the revert.

# Done when

A --sync merge in a worker worktree takes the trunk's version of every tracked .fgos/ file the branch did not change (proof: a sync test where the trunk changes a skip-worktree tracked .fgos file after the base and the merged tree carries the trunk's bytes).

# Notes

Reported by the lead of plan 261201-1240-land-judges-only-what-it-writes. Workaround used: a fresh worktree from the trunk tip (fgos worktree create --base origin/main) instead of --sync.

Plan 261205-1653 (2026-12-07): landed in e135932a71; scoped_commit_sync.rs and docs/platform/git/spec.md.

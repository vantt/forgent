---
id: p-4jpgmobpcn
title: worktree targets --reap keeps a finished lane's build directory because lane matching is by substring
status: proposed
area: distribution
workType: bug
created: 2026-12-31
createdBy: supervisor:fgos-bzaq@fg-server
---

# Why

On fg-server on 2026-12-31 free disk fell under the 20 GB start floor and reviewers of a running plan were refused held-low-disk. The largest idle item was targets/261229-1144-on-demand-observer-p01-r2, 27 GB. Its plan is done and its worktree is gone, yet `fgos worktree targets` reports laneOpen: true, so --reap and the keeper keep it (outcome lane-open). By reading the code, lane_is_open in packages/distribution/rust/src/targets.rs matches when either name contains the other, so the leftover worktree 261229-1144-on-demand-observer-p01 holds the lane ...-p01-r2 open. That worktree is itself never removed: its only change is an edited .cargo/config.toml, reported as worktree-dirty-preserved.

# Done when

A lane whose own worktree is gone is reported closed and reaped even when a worktree whose name is a prefix of it still exists, and a lane whose own worktree exists is still kept. A test in the owning targets test file covers both.

# Notes

Not reproduced with a test; the cause is read from the code and matches the listing. Check why the match was made loose (release and suffix lane names) before tightening it. Current cleanup of the 27 GB directory is a separate one-off for the secretary or owner.

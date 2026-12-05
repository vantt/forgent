---
id: p-owuhoifa2p
title: Dead land candidates (19, about 17 GB) are refused by worktree remove and the shared land cargo target (70 GB) has no budget trim, so the disk falls to 22-31 GB (git and release, priority high)
status: proposed
priority: P1
area: git
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

On 2026-12-04 the root disk fell to 31 GB free at 14:57 and was 22 GB free (96 percent used) at 15:05. .fgos/runtime/git-candidates holds 19 land candidate worktrees of dead land runs (the pid is gone), about 17 GB. fgos worktree remove refuses them: worktree-dirty-preserved, one delivery-unproven, one resource-recovery-required, so nothing reclaims them. The shared land Cargo target .fgos/runtime/land/cargo-target grew to 70 GB with no budget trim. p-l57a7tjhu7 (retained land chains of an ended session, done) fixed the clean-terminal case; these are the cases it did not free. p-ces4w7vbsi (reap targets of closed lanes) covers per-lane targets, not the shared land target.

# Done when

A dead land run's candidate worktree is reclaimed through one door that keeps unmerged work in a named place or refuses with the exact next verb, for each of the three refusal states (dirty preserved, delivery unproven, resource recovery required); the shared land cargo target has a size budget that is trimmed when no build runs; both have owning tests; the 19 current candidates are cleared or each named with a reason; free disk stays above a stated floor under a normal day of lands.

# Notes

From lead:SUPERVISOR 2026-12-04 15:00. Related: p-np7smclwwk (unit worktrees share the land target), p-ces4w7vbsi (closed-lane target reaper), p-l57a7tjhu7 and p-2pv5c5o25g (done). The planner should fold this into plan 261204-1134 next to p-np7smclwwk. Disk is near full now; the supervisor owns any manual cleanup, never a hand rm.

2026-12-05 19:40 (supervisor, from lead:SUPERVISOR cleanup answer): after a reap the land cargo target refilled from 0 to 44 GB within 8 minutes, and was 49 GB at 19:42 with 36 GB free on /. It is the main disk filler. The budget trim in f5471314fb is not active yet: it waits for a release, and releases are blocked (q-5fmeb5kwxr). Once it is active, check that a trim that runs only between builds keeps free disk above the floor when one gate build alone adds about 44 GB.

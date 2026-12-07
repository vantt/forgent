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

2026-12-05, plan 261204-2320: the code landed at f5471314fb, and this row stays open on one live criterion only.

Built. `free_retained_land` still tries the normal release and, when the refusal names `worktree-dirty-preserved`, `worktree-delivery-unproven` or `resource-recovery-required`, calls `GitDriver::reclaim_refused_land_candidate`, which reclaims a candidate whose tip is on the destination by ancestry or tree and whose dirt the destination already holds, and keeps one that still holds work not on the destination with a note naming the path, the unmerged commits or dirty files, `git -C <path> status` and the exact `fgos worktree remove ... --delivered-to` or `fgos git recover` verb. The reclaim takes the destination's merge slot, checks liveness and custody before rewriting anything, and its removal id hashes the same inputs as the evidence digest. The shared land target has a size budget, `cleanup.landTargetBudgetGb` (default 60 GiB, about one full build; 0 sets none): `trim_to_budget` stays pure and `trim_land_target` runs from `fgos worktree remove`, `fgos worktree targets` and the land verb's result, reporting `landTarget`, keeping the target when a process uses it or a land holds the target branch's merge slot, and never following a symlinked output directory. Owning tests: `packages/git/rust/tests/incidents.rs` (the three refusal states, freed when delivered, kept and named when not) and `packages/distribution/rust/tests/targets.rs` (idle trimmed, in use kept).

Still waits: the live half — free disk staying above a stated floor over a day of lands — needs a release that carries f5471314fb to be activated, because the land that produced it ran on the previously activated release and so trimmed nothing and reclaimed nothing; the target was 55 GB against the new 60 GiB budget and free disk 59 GB of 457 GB at close. Of the 22 candidates on this machine (19 GB), 4 are delivered and 18 are not proven; every state, size, tip, subject and dirty file is listed in `plans/261204-2320-stabilize-land-heads-units/reports/phase-07-dead-candidates-and-land-target-budget.md` section "Step 4". The 18 not proven are kept, never removed: removal needs a person to judge each one.

2026-12-05 19:40 (supervisor, from lead:SUPERVISOR cleanup answer): after a reap the land cargo target refilled from 0 to 44 GB within 8 minutes, and was 49 GB at 19:42 with 36 GB free on /. It is the main disk filler. The budget trim in f5471314fb is not active yet: it waits for a release, and releases are blocked (q-5fmeb5kwxr). Once it is active, check that a trim that runs only between builds keeps free disk above the floor when one gate build alone adds about 44 GB.

2026-12-05 23:24 (supervisor, from help event 2a3e4d03ae892313, lead:SUPERVISOR): free disk on / fell to 1G at 23:21. Cargo caches held about 200G: the main checkout build dir 95G, a new release-check target `.fgos/runtime/release/cargo-target` 51G (added by plan 261205-0611 phase 2, with no size budget), and the land target 50G, which sits under its 60G `cleanup.landTargetBudgetGb` and so is never trimmed; worktrees held 87G more and git candidates 19G. lead:SUPERVISOR recovered to 52G with cargo clean of the land target (no land running) and removal of old /var/tmp/r release dirs. This widens the done-when (filed here because `backlog add` refused it as a near duplicate of this row): every shared cargo target, the release-check target included, has a budget sized to the disk, and the sum of all budgets plus a free-space floor cannot exceed the disk. Fits plan 261205-1653-stabilize-speed-resources-and-flaky-tests (speed, memory, disk).

2026-12-07 13:50 (secretary, from lead:SUPERVISOR mail 7ab1d38125a5dbc8, reported as an owner order; filed here because `backlog add` refused a new row as a near duplicate of this one): the root disk hit 100 percent (0 bytes free) at about 13:10, which broke every worktree remove (removing needs space too) and likely the EDQUOT errors and test flakes of that day. Causes found: (1) release-check worktrees (`forgent-worktrees/release-check-chk-*`) are never removed when the check ends: 10 of them, 24 GB, each dirty with a regenerated `mutation-census.v1.json` and ignored skill dirs, so `fgos worktree remove` refuses them without `--discard-ignored`; (2) the shared release cargo dir holds 96 GB of debug output from the gate's `cargo test`; (3) the land cargo dir is 60 GB and counted within budget, so `worktree targets --reap` keeps it; (4) 133 worktrees use 101 GB. lead:SUPERVISOR freed 22 GB by hand with owner approval (9 release-check worktrees removed with `--discard-ignored`, and the npm cache). Evidence: its `du` output of 2026-12-07 13:12.

Widens the done-when: a release check removes its own worktree when it ends, including the dirty regenerated files; the release cargo dir has an enforced disk budget (this repeats the 2026-12-05 23:24 note); and a free-space floor stops new compiles before the disk reaches 0 bytes. Related: p-q7rjys3wgu (EDQUOT on /tmp, speed phase 8). Tier 1 stability under the standing order of 2026-12-07 10:40.

Evidence, 2026-12-07 14:20: release run c-1518534-1796626926937 failed checks only on disk: 2 of 6697 tests, mailbox-live-confined.test.mjs:441 (copyfile errno -122 EDQUOT) and test-select-mutate.test.mjs:366 (git worktree add failed); the disk stood at 96% (21 GB free). Releases wait until the disk has room.

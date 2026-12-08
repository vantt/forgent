# Phase 5: M1 close and rc A

Parked: rc.18 (v0.2.0-rc.18, sha256:73f281a43104f085c3d445c00ae0296eae5b70e41fd1ee10e8237fd87fd39354, from main 52b4fb726b, active 2026-12-08T20:22:03Z) serves phases 5 and 9; waiting for the host-step live proofs (shaper probe, periodic review run, session read, standing-order keeper decision) requested in event 6b4ae99f1178c54a; lifts: lead:SUPERVISOR

Criteria 8 (first half) and 9. Depends on phases 1, 3, 4. Integration phase of milestone 1.

## Inputs

- The landed branches of phases 1, 3, 4. `docs/platform/packaging-distribution/` (manual rc route used by the
  umbrella plan: standing orders 2026-12-06 07:22, 2026-12-07 10:40). The umbrella plan's close phases as shape.

## Footprint

`plans/261208-1813-no-waiting-on-people/reports/live-m1.md` only.

## Steps

1. Merge the phase branches into one integration worktree (`fgos worktree create`) and run the full gate:
   `fgos release check --worktree <integration worktree>`. Fix regressions in the owning phase, not here.
2. Ask lead:SUPERVISOR for rc A (built on fg-server2, staged with the same digest) with
   `fgos supervisor raise --kind coordination-help --ref plan:261208-1813-no-waiting-on-people --reason "<rc A: tip sha, release check ticket>"`.
   Until the digest is recorded this phase is `parked` with `Parked: waiting for rc A; lifts: lead:SUPERVISOR`.
3. After activation, record live evidence in `reports/live-m1.md`: (a) a plan closing (or a freed lane) followed by one
   planner opened for the standing order's next step, with the keeper decision event ids and the planner handle, no
   supervisor wake in between; (b) a throwaway confined shaper (`fgos session start shaper --name no-waiting-probe`,
   executor supervisor) recording one owner question, whose id `fgos questions` lists, then cancelled; (c) one
   `fgos session read <lead role>` that shows only that lead's pane.
4. Only then does wave 4 start.

## Verify

`fgos release check` passes, `npm test` and `cargo test --workspace` are green on the integrated tree, and the report
holds the rc digest and the three pieces of evidence.

## Rollback

Activate the previous release through lead:SUPERVISOR; revert the phase commits.

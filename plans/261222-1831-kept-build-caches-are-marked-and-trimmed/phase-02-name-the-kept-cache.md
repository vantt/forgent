# Name the cache that stays over budget

## Inputs

- `apps/fgos/src/wiring/supervision.rs`: `tend_disk`, `run_sweep_steps`, `sweep_targets`,
  `raise_tending_failure_with_detail`, `machine_id`, `iso_of`, `now_secs`, and the test struct `Raised`.
- `apps/fgos/src/wiring/worktree.rs`: the answer of `trim_land_target`, with the `overBudget` and `budget` fields phase 1
  added. The land cache's state is at the top level; the others are under `releaseTarget`, `seatTarget` and `headTargets`.
- `apps/fgos/tests/supervision_verbs.rs`:
  `a_keeper_run_below_the_disk_floor_trims_an_idle_head_target_over_its_budget`.
- `plan.md`: the facts and criterion 3.

## Files it may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `docs/platform/supervision/spec.md`,
`packages/git/contracts/mutation-census.v1.json` (regenerated only),
`changelog.d/261222-1831-kept-build-caches-are-marked-and-trimmed.md`.

## Steps

1. Add a function that takes the trim's answer and lists the caches marked `overBudget`: the name (`land`, `release`,
   `seat`, or the head directory's name), the size left, the budget and the state text. It reads only its argument.
2. In the `targets` step of `tend_disk`, raise one event for each listed cache through
   `raise_tending_failure_with_detail`: rule `disk-sweep`, the cache name as subject, and a code made of
   `over-budget-kept`, the cache name, the machine id and the UTC day. The detail gives the path, the size and the budget
   in GiB, and the state. Without a readable machine id use `unknown-machine`; the event is still raised.
3. Keep `trim-failed` as it is. A cache whose trim failed is reported by that code only, not twice.
   Do not raise from `worktree targets --reap` or `worktree remove`: only the below-floor sweep raises.
4. Unit tests in `supervision.rs`, which also run inside a worker's sandbox:
   - an answer with an unmarked release cache and an in-use seat cache, both over budget, raises two events, each naming
     its own cache;
   - the same answer on the same day gives the same ids; another day or another machine gives other ids;
   - a cache within its budget, one without a budget, and a sweep that found the merge slot taken raise none.
5. One wiring test in `supervision_verbs.rs`: disk floor above the free space, release budget 1 GiB, a sparse 2 GiB file in
   the release cache and an open handle on its `.cargo-lock`. Two keeper runs leave exactly one event, which names
   `release`, and the file is still there. Use the file's existing sandbox skip. This test skips itself inside a sandbox,
   so the lead reports whether it really ran; a skipped test is not evidence for criterion 3.
6. In the supervision spec, paragraph "Disk sweep of the keeper run": the new event, its id and that it is raised only
   below the floor. Add one line to section 8 with the reason (129 GiB in silence on 2026-12-17).
7. Write the changelog fragment: one `- Fixed:` bullet covering the marking, the in-use check and the event.
8. Run `verify.regenerate.run` from `.fgos/config.yaml` and commit what it changed.

## Verify

`cargo test -p fgos over_budget`, `cargo test -p fgos --test supervision_verbs disk_floor`, then
`fgos coding test run --base <commit before this phase>`. Name the new tests so that these filters select them. Pass: all
green, with no skip line for the new wiring test in the lead's own run or in the closing gate. If both skip it,
criterion 3 is not proven: the lead gets it run outside a sandbox before the land, and does not close on the skip.

## Rollback

Revert the phase commit. Events already raised stay in the queue and are handled as usual.

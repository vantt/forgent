# Phase 2: The candidate holds only the changed files

Capability: code:implement. Decision: D5. Criteria: 4, 5, 6.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design, "Candidate".
- `reports/planner-261226-1516-baseline.md`: the Git commands that were tried and what they gave.
- `packages/git/rust/src/worktree.rs`: `create_detached_worktree`, `create_worktree_locked`, `skip_worktree_call`,
  `reconcile_worktree_error`, `materialize_committed_state`.
- `packages/git/rust/src/land.rs`: `prepare_land`, `build_candidate`, `remove_failed_candidate`, the candidate check at
  the start of `publish_land_with_settle`, `land_checkout_proof`.

## Files

The footprint of phase 2 in `plan.md`.

## Steps

1. Write the test of criterion 4 and see it fail on today's code: the candidate holds every tracked file.
2. In `worktree.rs`, give the land a crate-private way to create its candidate through the same journalled creation: add
   the worktree with `--no-checkout`, read the base commit into its index, and mark every entry skip-worktree through
   `update-index -z --skip-worktree --stdin`. All of it happens before the creation's outcome is recorded, so a finished
   creation is always clean. `create_detached_worktree` keeps its signature and its full checkout for other callers.
3. In `land.rs`, `prepare_land` uses it. `build_candidate` no longer calls `materialize_committed_state`; the other
   caller of that function, in `packages/session-host`, keeps it. The merge, the commit, the publish check, the proof
   and the removal stay as they are.
4. Tests whose subject changes:
   - `a_land_clears_skip_worktree_on_tracked_state_files_and_restores_them_from_the_target` in `tests/land.rs`: the
     candidate no longer holds an unchanged state file. The test of criterion 4 takes over, with a tracked `.fgos/` file
     the branch changes and one it does not.
   - `current_target_is_pinned_after_destination_acquisition_and_replays_after_cleanup`: read `b` from the candidate
     commit instead of from disk, since the branch does not change it.
   - `test/git/land.test.mjs`, the test about stripped store bytes: read the config from the candidate commit.
5. Add the crash case of criterion 6, stopping between the `--no-checkout` creation and the filled index.

## Verify

`cargo test -p fgos-git -p fgos-land -p fgos-durable-file`, then `node --test test/git/land.test.mjs`, then
`fgos coding test run --base 261226-1516-land-fsync-and-candidate-cost/plan`. Pass: all green.

## Rollback

Revert the phase's commits. A small candidate left behind by a crash is an ordinary linked worktree that an older
release lists and removes.

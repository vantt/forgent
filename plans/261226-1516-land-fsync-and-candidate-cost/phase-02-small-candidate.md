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

1. Write the tests of criteria 4 and 5 first. On today's code the first fails because the candidate holds every tracked
   file. Take the expected result from a merge in a full checkout of the target, never from `merge-tree` run inside the
   candidate, which repeats the candidate's own mistake.
2. In `worktree.rs`, give the land a crate-private way to create its candidate through the same journalled creation: add
   the worktree with `--no-checkout`, read the base commit into its index, mark every entry skip-worktree through
   `update-index -z --skip-worktree --stdin`, then clear the mark on every tracked `.gitattributes`, nested ones included,
   and write those files with `checkout-index`. All of it happens before the creation's outcome is recorded.
   `create_detached_worktree` keeps its signature and its full checkout for other callers.
3. In `land.rs`, `prepare_land` uses it. `build_candidate` no longer calls `materialize_committed_state`; the caller in
   `packages/session-host` keeps it. After the merge and `write-tree`, clear the mark on every path that differs between
   the target and that tree and still exists in it, before the candidate commit is checked out.
4. Every Git command that creates, fills or merges the candidate passes `-c core.sparseCheckout=false`, so a repository
   that uses sparse checkout behaves the same. The status reads of a land candidate pass `-c core.sparseCheckout=true` and
   `-c sparse.expectFilesOutsideOfPatterns=false`: the publish check, the clean check before
   removal, `git worktree remove` itself (its own check is the last guard before the files go), and the list of dirty files in `reclaim_refused_land_candidate`. The shared clean check decides by itself that a path
   is a land candidate (its creation record or its place under `git-candidates`), so `fgos worktree remove` on a kept
   candidate is covered too; it is not a flag the land passes. A worker's checkout has marked `.fgos` files and is judged
   as today.
5. Tests whose fixture changes; keep what they assert:
   - `a_land_clears_skip_worktree_on_tracked_state_files_and_restores_them_from_the_target` in `tests/land.rs`: its
     behaviour is gone. The test of criterion 4 owns tracked `.fgos/` files.
   - `current_target_is_pinned_after_destination_acquisition_and_replays_after_cleanup`: read `b` from the candidate
     commit, since the branch does not change it.
   - `a_dead_writers_candidate_whose_commits_are_not_on_the_destination_is_kept_and_named` in `tests/incidents.rs`: commit
     an edit of `a`, because `git commit -a` skips a marked file.
   - `test/git/land.test.mjs`: the test about stripped store bytes reads the config from the candidate commit. The
     staged-tampering test, which tampers with `a`, passes unchanged.
6. The crash case of criterion 6 goes through `prepare_land` and kills a Git child, as the existing kill cases in
   `land_crash_matrix.rs` do: after `--no-checkout`, after `read-tree`, and after the marks. No test-only switch.

## Verify

`cargo test -p fgos-git -p fgos-land -p fgos-durable-file`, then `node --test test/git/land.test.mjs`, then
`fgos coding test run --base 261226-1516-land-fsync-and-candidate-cost/plan`. Pass: all green.

## Rollback

Revert the phase's commits. An older release removes a finished small candidate. A half-made one is kept, as an
interrupted checkout is today.

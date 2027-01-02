# Phase 1: Sync takes the trunk's version of a hidden .fgos file

Capability: `code:implement`. Implements D1 to D5 and criteria 1, 2, 3 and the Sync part of 6.

## Inputs

- `plan.md` of this directory: facts 1 to 4 and 10, the approach, A1 and A3.
- `packages/git/rust/src/sync.rs`: `refresh_hidden_paths`, `start_sync_inner`, `branch_changed_paths`, `abort_sync_scoped`.
- `packages/git/rust/src/worktree.rs`: `staged_entry`, `same_as_index`. `packages/git/rust/src/scoped_commit.rs`: `is_store_path`, `tracked_inventory`, `stage_paths`.
- `packages/git/rust/tests/scoped_commit_sync.rs`: `a_sync_merges_over_a_hidden_file_rewritten_with_the_same_bytes` and
  `sync_prepare_keeps_a_trunk_only_store_change_and_restores_a_branch_store_change`, which own this behavior today.
- `apps/fgos/src/wiring/branch_refresh.rs`: `merge`, `Refresh`, `Refresh::reply`, which drop the warnings today.
- `docs/platform/git/spec.md` section 8.

## Files

`packages/git/rust/src/sync.rs`, `packages/git/rust/src/worktree.rs` (visibility of the two helpers only), `packages/git/rust/tests/scoped_commit_sync.rs`,
`apps/fgos/src/wiring/branch_refresh.rs`, `apps/fgos/tests/session_write_publish.rs`, `docs/platform/git/spec.md`.

## Steps

1. Write the tests of criteria 1 to 3 beside the two named above and see the differing-bytes, trunk-deleted, both-changed and abort cases fail.
   The absent case passes already; keep it as an assertion, not as a new test.
2. Directly before `git merge`, after the `TargetAttempt` record, select the paths that are under `.fgos/`, hidden, in the diff from the merge base to the
   target and also in the diff from HEAD to the target, and a regular file on disk, with no linked parent directory, that `same_as_index` says differs.
   Write each one's bytes with `hash-object -w --no-filters`, then restore them with `--literal-pathspecs restore --ignore-skip-worktree-bits --worktree`, paths on stdin.
3. Leave a directory, a link, a path under a linked directory or an absent path alone. Git then refuses all but the last, as today.
4. Name each replaced file and its blob id in the receipt's `warnings`, and in the `detail` of a refusal that follows. Add a warning for each store path
   returned to the branch's version although the trunk changed it. Pass the warnings through `branch_refresh.rs`.
5. Right after the store restore that follows the merge, mark again the restored paths that were hidden before the merge. This comes before the
   `unscopable-conflict-path` return.
6. In `abort_sync_scoped`, after the restores, mark every `.fgos/` path that HEAD tracks in the diff from HEAD to the target. Do not derive the set from the index:
   an unmerged path shows no flag, and a path restored before a process died is no longer in the owned set.
7. Keep `refresh_hidden_paths` for the same-bytes case; it still serves paths outside `.fgos/`.
8. Update the Sync paragraph of the spec through the documentation write door (`fgos doc locate`, `fgos doc ticket`, `fgos doc check`).

## Verify

`cargo test -p fgos-git --test all scoped_commit_sync` and `cargo test -p fgos --test session_write_publish`, then `fgos coding test run --base <branch point>`. Pass: all exit 0, and the new cases were seen red in
step 1 (output kept in `reports/`).

## Rollback

Revert the phase commit.

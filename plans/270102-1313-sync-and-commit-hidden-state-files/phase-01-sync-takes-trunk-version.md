# Phase 1: Sync takes the trunk's version of a hidden .fgos file

Capability: `code:implement`. Implements D1 to D5 and criteria 1, 2, 3 and the Sync part of 5.

## Inputs

- `plan.md` of this directory: facts 1 to 4, the approach, A1 and A3.
- `packages/git/rust/src/sync.rs`: `refresh_hidden_paths`, `start_sync_inner`, `branch_changed_paths`, `abort_sync_scoped`.
- `packages/git/rust/src/worktree.rs`: `staged_entry`, `same_as_index`. `packages/git/rust/src/scoped_commit.rs`: `is_store_path`, `tracked_inventory`, `stage_paths`.
- `packages/git/rust/tests/scoped_commit_sync.rs`: `a_sync_merges_over_a_hidden_file_rewritten_with_the_same_bytes` and
  `sync_prepare_keeps_a_trunk_only_store_change_and_restores_a_branch_store_change`, which own this behavior today.
- `docs/platform/git/spec.md` section 8.

## Files

`packages/git/rust/src/sync.rs`, `packages/git/rust/src/worktree.rs` (visibility of the two helpers only), `packages/git/rust/tests/scoped_commit_sync.rs`,
`docs/platform/git/spec.md`.

## Steps

1. Write the tests of criteria 1 to 3 beside the two named above and see the differing-bytes, trunk-deleted, both-changed and abort cases fail.
   The absent case passes already; keep it as an assertion, not as a new test.
2. Before the merge, and after `refuse_lossy_merge`, select the paths that are under `.fgos/`, hidden, in the diff from the merge base to the target
   (not from HEAD: a path only the branch changed must keep its local bytes), and a regular file on disk that `same_as_index` says differs.
   Restore them with `--literal-pathspecs restore --ignore-skip-worktree-bits --worktree`, paths on stdin.
3. Leave a directory, a link or an absent path alone. Git then refuses the first two, as today.
4. Add one entry to the receipt's `warnings` naming the files whose local bytes were replaced.
5. Right after the store restore that follows the merge, mark again the restored paths that were hidden before the merge. This comes before the
   `unscopable-conflict-path` return.
6. In `abort_sync_scoped`, read which owned store paths are hidden in the index, or gone from it, before restoring; mark them again after.
7. Keep `refresh_hidden_paths` for the same-bytes case; it still serves paths outside `.fgos/`.
8. Update the Sync paragraph of the spec through the documentation write door (`fgos doc locate`, `fgos doc ticket`, `fgos doc check`).

## Verify

`cargo test -p fgos-git --test scoped_commit_sync`, then `fgos coding test run --base <branch point>`. Pass: both exit 0, and the new cases were seen red in
step 1 (output kept in `reports/`).

## Rollback

Revert the phase commit.

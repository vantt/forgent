# Phase 2: A scoped commit includes the hidden .fgos file it declared, then verify and land

Capability: `code:implement`. Implements the second half of row `p-e3arjew7jh`, criteria 4 and 5, and closes the plan.

## Inputs

- `plan.md` of this directory: facts 5, 6 and 8, the approach and A2. The result of phase 1, merged into the plan branch.
- `packages/git/rust/src/scoped_commit.rs`: `scoped_commit_pinned` and the function it calls, `dirty_paths`, `stage_selected`, the `snapshot` and its restore.
- `packages/git/rust/tests/scoped_commit_sync.rs`: `scoped_commit_drops_store_paths_and_ignores_absent_skip_worktree_paths` and
  `scoped_commit_takes_a_literally_declared_store_file_but_not_other_store_paths`.
- `docs/platform/git/spec.md` section 8, `docs/platform/agent-context-engine/spec.md` section 7, `changelog.d/README.md`.

## Files

`packages/git/rust/src/scoped_commit.rs`, `packages/git/rust/tests/scoped_commit_sync.rs`, the two specs,
`changelog.d/270102-1313-sync-and-commit-hidden-state-files.md`.

## Steps

1. Extend the second test named above with the cases of criterion 4 and see the declared hidden file missing from the commit.
2. Add to the selection each hidden path that is under `.fgos/`, matched by `matches_including_store` for the request's `writes`, and a regular file on
   disk that differs from the index. Do it where the selection is built, not in `dirty_paths`: its other callers report state.
3. In `stage_selected`, clear the flag of the selected hidden paths, add, and mark them again, also when the add fails. Do not use
   `git add --sparse`: it exits 0 and stages nothing for these paths.
4. Keep the selected hidden paths in the rollback snapshot, whose filter drops every hidden path today.
5. Correct both specs through the documentation write door and add the changelog fragment (`- Fixed:`), covering both phases.
6. On the plan branch with both phases merged, run the pre-land verify, compare any red with the branch point, and land.
7. Write the closing report, with criterion 6 as the named follow-up: open its backlog row with owner `supervisor` and a due time 24 hours after
   the release that carries this plan is activated.

## Verify

`cargo test -p fgos-git --test scoped_commit_sync`, then `fgos coding test run --base <branch point>`; on the plan branch
`fgos coding verify --base main --worktree <plan-branch worktree>` answers `passed`.

## Rollback

Revert the phase commit; after the land, revert the land commit.

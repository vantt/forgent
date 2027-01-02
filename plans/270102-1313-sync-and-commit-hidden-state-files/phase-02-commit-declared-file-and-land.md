# Phase 2: A scoped commit includes the hidden .fgos file it declared, then verify and land

Capability: `code:implement`. Implements the second half of row `p-e3arjew7jh`, criteria 4, 5 and 6, and closes the plan.

## Inputs

- `plan.md` of this directory: facts 5, 6, 8, 9 and 10, the approach and A2. The result of phase 1, merged into the plan branch.
- `packages/git/rust/src/scoped_commit.rs`: `scoped_commit_pinned` and the function it calls, `dirty_paths`, `stage_selected`,
  `stage_healed`, `heal_corrupt_objects`, the `snapshot` and its restore.
- `packages/execution/engine/src/unit_run/git_port.rs` (`paths_outside_scope`), `run.rs` (`self_widened_paths`, `scope_rule`) and
  `packages/execution/engine/src/assignment/write_scope.rs` (`matches_write_scope`).
- `packages/git/rust/tests/scoped_commit_sync.rs`: `scoped_commit_drops_store_paths_and_ignores_absent_skip_worktree_paths` and
  `scoped_commit_takes_a_literally_declared_store_file_but_not_other_store_paths`.
- `docs/platform/git/spec.md` section 8, `docs/platform/agent-context-engine/spec.md` section 7, `changelog.d/README.md`.

## Files

`packages/git/rust/src/scoped_commit.rs`, `packages/git/rust/tests/scoped_commit_sync.rs`, `packages/execution/engine/src/unit_run/git_port.rs`,
`packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/tests/unit_run.rs`, the two specs,
`changelog.d/270102-1313-sync-and-commit-hidden-state-files.md`.

## Steps

1. Extend the second test named above with the cases of criterion 4 and see the declared hidden file missing from the commit.
2. Add to the selection each hidden path that is under `.fgos/`, named by an exact entry of the request's `writes`, and a regular file on
   disk, with no linked parent directory, for which Git would stage a change: compare the mode, and the hash taken with the path's own filters (not
   `same_as_index`, which compares raw bytes, so a line-ending difference would select a file that stages nothing and refuse the commit). Do it where the selection is built, not in `dirty_paths`: its other callers report state.
3. Decide the hidden set once, at selection. In each staging round clear the flag only of entries the index still has (`heal_corrupt_objects` removes some), add,
   and mark the set again, also when the add fails and after the `reset` of the failure path. Do not use
   `git add --sparse`: it exits 0 and stages nothing for these paths.
4. Keep the selected hidden paths in the rollback snapshot, whose filter drops every hidden path today.
5. Judge committed paths with `matches_write_scope` in `paths_outside_scope` and `self_widened_paths`, and prove criterion 5 in the engine's own tests.
6. Correct both specs through the documentation write door and add the changelog fragment (`- Fixed:`), covering both phases.
7. On the plan branch with both phases merged, run the pre-land verify, compare any red with the branch point, and land.
8. Write the closing report, with criterion 7 as the named follow-up: open its backlog row with owner `supervisor` and a due time 24 hours after
   the release that carries this plan is activated.

## Verify

`cargo test -p fgos-git --test all scoped_commit_sync` and `cargo test -p fgos-execution-engine --test unit_run`, then `fgos coding test run --base <branch point>`; on the plan branch
`fgos coding verify --base main --worktree <plan-branch worktree>` answers `passed`.

## Rollback

Revert the phase commit; after the land, revert the land commit.

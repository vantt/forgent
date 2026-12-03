# Phase 9: Two addon entries retired

Capability: `code:implement`. Wave 2, after phases 1 (`incidents.rs`) and 6 (`commit-parent-death.test.mjs`).
Row: `p-t7lplkrfue`.

## Inputs

- `plan.md` Outcome 9, criterion 9; the row (Done when).
- Addon entries `readGitStatus` and `recoverGitOperations` at `packages/git/node-addon/src/git.rs:238,252`; their
  registration in `packages/git/node-addon/src/lib.rs`; facade wrappers under `src/git/` (`rg -n
  'readGitStatus|recoverGitOperations' src`).
- Node callers: `test/git/worktree-recovery.test.mjs:11`, `test/git/commit-parent-death.test.mjs:75`,
  `test/direct/merge-gate.test.mjs:454`, and `test/git/native-load.test.mjs:294,307,324,340` (probes state-root
  loading; needs another entry, not plain deletion).
- `packages/git/rust/tests/incidents.rs:208`
  (`recovery_releases_the_callers_retained_land_and_only_names_another_writers`) and 275: the Rust proof that recovery
  keeps another writer's operation.

## Files it may write

`packages/git/node-addon/src/git.rs`, `packages/git/node-addon/src/lib.rs`, `src/git/**`,
`test/git/worktree-recovery.test.mjs`, `test/git/commit-parent-death.test.mjs`, `test/git/native-load.test.mjs`,
`test/direct/merge-gate.test.mjs`, `packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/incidents.rs`, and its
report.

## Steps

1. Confirm the Rust test owns "another writer's operation is kept"; extend it if a case of the Node tests is missing.
2. Point `native-load.test.mjs`'s state-root probes at another addon entry that loads the same state root.
3. Delete the two entries, their facade wrappers, and the Node tests (or test cases) that only proved them; name in the
   report the Rust test that now owns each retired case. Delete `incidents::read_git_status` too if nothing else calls it.

## Verify

`node --test test/git/ test/direct/merge-gate.test.mjs`; `cargo test -p fgos-git --test incidents`; `cargo build -p
fgos-node-addon`. Pass condition: criterion 9.

## Rollback

Revert the phase's merge commit.

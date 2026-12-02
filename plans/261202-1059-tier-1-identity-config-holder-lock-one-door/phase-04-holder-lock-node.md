# Phase 4: Holder-lock Node: hot guard rule to Rust, spawnWithLocks gone

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-mlfz6seyx3`, `p-gh4e2vqm64`.

## Inputs

- `plan.md` Outcome 4, criterion 5.
- The two rows under `plans/backlog/`.
- `src/holder-lock/hot-guard.mjs` (72 lines; it uses `node:child_process` and `node:module`), held at kernel in
  `components.yaml` (read only; phase 8 removes it).
- `packages/holder-lock/rust/src/hot_record.rs`, `lib.rs`; `packages/git/node-addon/src/holder_lock.rs` (`holderLock`
  namespace).
- `src/holder-lock/index.mjs` `spawnWithLocks` (about 592-640) and its only caller,
  `test/holder-lock/facade-multiprocess.test.mjs` (18, about 128).

## Files it may write

`src/holder-lock/hot-guard.mjs`, `src/holder-lock/index.mjs`, `test/holder-lock/facade-multiprocess.test.mjs`,
`packages/holder-lock/rust/src/hot_record.rs`, `packages/holder-lock/rust/src/lib.rs`,
`packages/git/node-addon/src/holder_lock.rs`, and its report.

## Steps

1. Move the hot guard's rule into the crate next to `hot_record.rs`, exported through `holderLock`. `hot-guard.mjs`
   keeps only its file and process adapter and the same exports.
2. Delete `spawnWithLocks` and the test cases that only prove it (L10). If a live caller exists on main when the
   phase runs, name it in the report and keep the function.

## Verify

`node --test test/holder-lock/`, `cargo test -p fgos-holder-lock`, `cargo test --locked -p fgos-node-addon`,
`node --test test/architecture.test.mjs`. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.

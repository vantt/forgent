# Phase 6: Two tests that pass falsely or flake get their cause fixed

Capability: `code:implement`. Rows: `p-2ti4sg4kph`, `p-wwegrs5c6e`. Depends on phase 15: a write seat had no host
binary, so the rule-compiling and mailbox tests could not run there (run of 2026-12-07, outcome blocked).

## Facts

- p-2ti4sg4kph: in a linked worktree every tracked `.fgos` file is skip-worktree (`packages/git/rust/src/worktree.rs`
  about :1013/:1035), so `test/setup/instruction-projections.test.mjs` compares the generated projection with a
  working-tree file that never changes and passes falsely. The projection path is in
  `src/setup/instruction-projections.mjs` (about :21).
- p-wwegrs5c6e: "two heads in two sandboxes share one record" (`test/scripts/mailbox-live-confined.test.mjs` about
  :391-440) found "both heads registered" null in CI on 2026-11-16; no cause named. The same flake is phase 1 of draft
  plan `261117-0831-mail-frame-reword-remeasure`.

## Files

`test/setup/instruction-projections.test.mjs`, `test/scripts/mailbox-live-confined.test.mjs`, `reports/phase-06-tests.md`.

## Steps

1. The projections test reads the staged file (`git show :<path>`) and fails when it differs from a fresh render; it
   still reads the working tree in the main checkout.
2. Reproduce the mailbox flake under load (`node --test` with `--test-concurrency` raised, 20 runs); find what leaves
   a registration missing (for example a hook that skips its drain on a held lock) and fix that cause; never lengthen a
   wait. A fix outside the test file goes through `fgos supervisor widen`.
3. Report the mailbox cause with its evidence in `reports/phase-06-tests.md`.

## Verify

`node --test test/setup/instruction-projections.test.mjs` passes in the main checkout and fails in a worktree with a
stale staged projection; the mailbox test passes 20 runs in a row.

## Rollback

Revert the phase commit.

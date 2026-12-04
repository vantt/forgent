# Phase 2: A land dead before its attempt blocks no one

Capability: `code:implement`. Wave 2, after phase 1 (a wrong "dead" here would close a live writer's chain). Row:
`p-m5m2gjh2mt` (T2, git; P1).

## Inputs

- `plan.md` Outcome 2, criterion 2; the row's Why and Done when.
- `packages/git/rust/src/land.rs` near 540-560: the prior-chain loop refuses `land-abandoned-writer-mismatch` when a
  pre-attempt chain (`Intent`, `Prepared`, `LandVerified`) belongs to another writer; the same writer's chain is
  appended `AbandonedBeforeAttempt`.
- How `fgos git recover` already judges a writer dead (the `writer_is_dead` port the land ports carry, see
  `apps/fgos/src/wiring/session_write_publish.rs` near 444); the process judge (phase 1).
- Tests: `packages/git/rust/tests/land.rs`, `packages/git/rust/tests/recovery_matrix.rs`.

## Files it may write

`packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `packages/git/rust/tests/recovery_matrix.rs`, its
report.

## Steps

1. When the prior chain's writer is another writer, ask the same dead-writer judgment recover uses: dead, append
   `AbandonedBeforeAttempt` and go on; alive or unknown, keep refusing by name. Reuse the existing port; add no second
   judge.
2. Tests: a dead other writer's pre-attempt chain no longer blocks the next land; a live one still refuses; a chain past
   its attempt step is never touched.

## Verify

`cargo test -p fgos-git`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit.

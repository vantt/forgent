# Phase 2: One temp-name rule

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-l4xjlagbko`.

## Inputs

- `plan.md` Outcome 2, criterion 2; the row (Done when).
- `packages/execution/engine/src/credentials/store.rs:419` `is_durable_temp`, a copy of
  `fgos_durable_file::is_own_temporary` (`packages/durable-file/rust/src/lib.rs:427`).
- The store's sweep that calls it, and its existing tests (in-file or `packages/execution/engine/tests/`).

## Files it may write

`packages/execution/engine/src/credentials/store.rs`, and its report.

## Steps

1. Replace `is_durable_temp` with `fgos_durable_file::is_own_temporary` (add the dependency only if the engine lacks
   it; then ask the lead to widen for `packages/execution/engine/Cargo.toml` and `Cargo.lock`). Delete the copy.
2. If the two rules differ, say how in the report; the shared leaf's rule wins, and a temp the old copy matched but
   the leaf does not is named.

## Verify

`cargo test -p fgos-execution-engine`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit.

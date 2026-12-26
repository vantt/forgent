# Phase 12: The old paths go, ledgers are declared, trial on real data

Capability: `code:implement`. Decisions: L10, X4, X5, X6, criteria 9, 10, 15; §6.11 (flaky tests).

## Inputs
- The old modules in `packages/store/rust/store/src`; `packages/execution/node-addon/src/event_store.rs` (or its renamed file);
  the six flaky-test rows of §6.11; the consumers' stream contracts.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Check whether anything but tests and scripts calls the store part of the Node addon; if not, delete it with its tests and
   name the Rust test that owns each behaviour.
2. Delete the old crate `packages/store/rust/store`: open segments, `promote`, rotation, checkpoints and the moved git code. Keep a reader of the old files inside the conversion
   only. For each deleted test name its successor or the behaviour that is gone; settle the six flaky-test rows this way.
3. Delete `consumers.v1.json` and the embedding in `build.rs` (L1); the programs hand in the owners' files
   since phases 10 and 11. Add the empty modules
   phases 16 to 21 fill, so that none of them edits a shared `lib.rs`; the end of a store command already calls the empty
   `retention.rs`, so phase 20 needs no file of phase 19. Add the store's own event type for a lost writer.
4. Add the architecture checks of criteria 9 and 15: no assembly, no store lock and no SQL on the store's data
   elsewhere, and no component name in `packages/store` (tests aside). SQLite code for other data stays (`packages/execution/engine/src/credentials/sqlite.rs`, the vendored pkm).
5. Convert a full scratch clone of this repository with its events, run the normal verbs against it, go back, run the
   previous release on it.

## Verify
`fgos coding test run --base store-fast-front/plan`, `fgos coding authority check --all`, and
`cargo run --release -p fgos-store-open --example split-parity -- <copy>`. Pass: no new red, identical reads. The public surface matches the table
in `plan.md`. Then land point three.

## Rollback
Before landing, revert. After it: `fgos events revert-conversion` in each converted clone (it also drains the ref chains), then the previous release.

# Phase 10: Delete the per-project timer writer

Decision D3 (one source of pulses); design principle 1 (replace a mechanism, delete the old path).

## Inputs

- `packages/distribution/rust/src/timer.rs` and every caller found with `impact` and `rg`; the door row and its exact counts
  (`test/architecture.test.mjs`, "managed timer").

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Delete rendering, enabling and checking of the per-project pulse unit, with their tests and goldens. Name in the commit the test that now owns
   each behaviour, or say that the behaviour is gone.
2. Keep recognising and removing the four marked kinds (`scheduler`, `mailbox-sync`, `account-probe`, `watcher`), the stranded-unit listing, and reading a
   unit's environment: the move and `stranded-timer-units` need them.
3. Move the test in `apps/fgos/src/wiring/doctor/mailbox.rs` that installs a unit through the deleted code to a written unit file, and correct the
   comments in `apps/fgos/src/wiring/scheduler.rs`. Lower the door's counts to the new exact numbers.
4. Correct text that names the OS timer as the pulse's source in `packages/scheduler/authority-row.json`, `packages/scheduler/rust/src/ports.rs` and the
   scheduler row of the component model; render the views.

## Verify

`cargo test --locked -p fgos-distribution -p fgos-scheduler`, `node scripts/run-tests.mjs test/architecture.test.mjs`,
`fgos coding authority render --check`, and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; the writer comes back unused.

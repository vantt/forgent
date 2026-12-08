# Phase 2: holder-lock under load

Parked: code landed (762cb29ba1) and cargo multiprocess passed 20/20; the Node borrow 20-run loop refuses lock-driver-unavailable from the confined lead seat; lifts: q-7ecqswecdn (an unconfined lead:SUPERVISOR seat on fg-server2).

Row: p-llul5d2tzw (npm 1513 "holder-lock 2000ms kill wait"; cargo multiprocess predecessor gate).

## Inputs

- `packages/holder-lock/rust/tests/multiprocess.rs` (line 166: "round N: acquired while the gate <pid> was still
  alive", seen round 13 in lead 1853 release check c-9788), `packages/holder-lock/rust/src/port.rs`
  (`DEFAULT_KILL_WAIT_MS = 2000`), the predecessor kill path in `packages/holder-lock/rust/src/`.
- `test/holder-lock/hold-transport-borrow.test.mjs` and `test/holder-lock/kill-wait.test.mjs` (the `killWaitMs: 2000`
  borrow cases).
- `docs/platform/holder-lock/spec.md` (read only), for the predecessor-kill contract.

## Footprint

`packages/holder-lock/rust/**`, `test/holder-lock/**`.

## Steps

1. Decide whether "acquired while the gate was still alive" is a product bug or a test race: read the kill
   path and the test's liveness probe. A gate that is a zombie (killed, not yet reaped) or a pid probed before the
   kill landed reads "alive" to `kill(pid, 0)`; the contract question is whether acquire must wait for the
   predecessor to be reaped or only signalled. Write the answer, with the code lines, in
   `reports/phase-02-holder-lock.md`.
2. If it is a product bug (the next holder proceeds while the predecessor still runs), fix the ordering in
   `packages/holder-lock/rust/src` and keep the test as the proof. If it is the test's probe, fix the probe (for
   example treat a zombie as gone, or wait on the gate's exit, not wall time).
3. Reproduce the npm 1513 failure: run the `killWaitMs: 2000` borrow cases with `--test-concurrency=6` beside a
   `cargo test --workspace`. Find what exceeds 2000 ms (the child's start under load vs the kill wait) and fix
   the assertion to prove the behaviour (the child is killed and reported) without a wall-clock bound that
   measures load; never just raise the number.
4. Run `cargo test -p fgos-holder-lock --test multiprocess` 20 times in a loop beside a parallel `cargo build`
   and the npm cases 20 times under load; record pass counts.

## Verify

`cargo test -p fgos-holder-lock` and `node scripts/run-tests.mjs test/holder-lock/*.test.mjs` exit 0; the 20-run counts in the
report are 20/20.

## Rollback

Revert the phase's commits.

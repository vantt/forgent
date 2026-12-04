# Phase 2 report: a land dead before its attempt blocks no one

Status: DONE_WITH_CONCERNS — one existing test outside the write scope encodes the old refusal and now fails.

## Changed
- `packages/git/rust/src/land.rs` (`prepare_land` prior-chain loop): a pre-attempt chain (`Intent`/`Prepared`/`LandVerified`)
  of another writer is closed `AbandonedBeforeAttempt` when `crate::incidents::writer_proven_dead` says dead, otherwise it
  still refuses `land-abandoned-writer-mismatch`. That is the one door `recover` and catch-up use. `prepare_land` carries
  no identity-proof port, and adding one would change its signature for callers outside the write scope, so it passes
  `&|_| false`: only the process judge (the chain's recorded writer process, phase 1 semantics) decides. Alive or
  unknown (no record, no pid) keep the refusal.
- `packages/git/rust/tests/land.rs`, three tests:
  - dead other writer's pre-attempt chain no longer blocks the next land and ends `AbandonedBeforeAttempt`;
  - live writer, and writer record with no pid (unknown), still refuse and leave the chain open;
  - a dead writer's chain past `TargetAttempt` is never closed by the land loop.

## Verify
`cargo test -p fgos-git --no-fail-fast`: every binary green except
`tests/land_crash_matrix.rs::sigkill_at_every_acknowledged_wal_pin_cas_checkout_and_receipt_boundary` (panic at line 169).
The new tests pass (`cargo test -p fgos-git --test land`).

## Concern / needs write outside scope
`land_crash_matrix.rs` lines ~160-171 SIGKILL a land child "fixture" and assert a successor's `prepare_land` is refused
with `land-abandoned-writer-mismatch`. The killed child's pid is now judged dead, so the successor goes on: that is the
new intended behaviour. The assertion must change to expect success (and the chain `AbandonedBeforeAttempt`); the owning
file is `packages/git/rust/tests/land_crash_matrix.rs`, outside this phase's scope. `tests/incidents.rs:540-553` still
passes because its chain's recorded process is the live test process.

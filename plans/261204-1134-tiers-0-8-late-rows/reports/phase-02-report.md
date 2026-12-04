# Phase 2 report: a land dead before its attempt blocks no one

Status: DONE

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
  Plus a rustfmt wrap of one assert.
- `packages/git/rust/tests/land_crash_matrix.rs` (SIGKILL matrix): the successor's `prepare_land` after a killed land child
  now goes on and the dead child's chain ends `AbandonedBeforeAttempt` at every boundary where the writer record exists and
  the process judge finds it dead. At boundaries before the writer record exists (e.g. `name-installed`) the writer is
  unknown and the refusal `land-abandoned-writer-mismatch` stays; the test asserts both paths and that at least one
  boundary closed. The live-writer refusal stays owned by `tests/land.rs` and `tests/incidents.rs`.

## Verify
`cargo test -p fgos-git` (all test binaries): green. `cargo fmt --all --check`: clean.

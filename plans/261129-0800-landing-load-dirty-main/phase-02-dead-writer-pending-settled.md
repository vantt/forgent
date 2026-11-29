# Phase 2: Catch-up settles a dead writer's pending Land

Honors D2 (§6.2): catch-up, holding the merge slot, runs the same dead-writer settle `recover` runs on pending Land
chains whose writer Identity proves dead, then continues; a live writer's chain still refuses with its code.
Criterion 2. Capability: `code:implement`. Runs after phases 1 and 4 (shares both land files).

## Inputs

- DISCUSSION §3 F6-F8; §6.2.
- `packages/git/rust/src/land.rs:732-857` (catch-up; local-ahead commits and the merge slot, `0b9e46f346`,
  `37e4ee7197`); the pending-chain refusal it raises today.
- `packages/git/rust/src/incidents.rs:483-627` (`recover_git_operations`; `RecoveryAuthority::recovered_by` for a
  dead chain writer `:527`; `writer_is_dead` closure; `is_main_checkout_catch_up` `:624`).
- Identity's `session_proven_dead` as `recover` gets it: follow the closure from `apps/fgos/src/wiring/` into
  `recover_git_operations` (`rg -n 'writer_is_dead|session_proven_dead' apps/fgos/src packages/git/rust/src`).
- `docs/platform/git/spec.md:198` (catch-up), the recover section.
- Tests: `packages/git/rust/tests/incidents.rs:262,275,288` (dead-writer recover cases),
  `packages/git/rust/tests/land_push_catch_up.rs`, `packages/supervision/rust/tests/land.rs`.

## Files it may write

- `packages/git/rust/src/land.rs`
- `packages/git/rust/src/incidents.rs`
- `packages/git/rust/tests/incidents.rs`
- `packages/git/rust/tests/land_push_catch_up.rs`
- `packages/supervision/rust/src/land.rs`
- `packages/supervision/rust/tests/land.rs`
- `apps/fgos/src/wiring/supervision.rs`
- `docs/platform/git/spec.md`
- `changelog.d/261129-0800-catch-up-settles-dead-writer-land.md`

## Steps

1. Impact upstream on the catch-up function and `recover_git_operations`.
2. Factor, inside `incidents.rs`, the per-chain dead-writer settle that `recover_git_operations` runs into one
   function both callers use (one door; no copy). `recover` keeps its exact behaviour and output.
3. In catch-up, while the merge slot is held: for each pending Land chain that blocks, if its writer is proven dead
   by the same `writer_is_dead` proof, settle it through that function and go on; otherwise refuse with today's code.
   The proof is passed in by the caller exactly as `recover` receives it (supervision land port / wiring); the git
   crate does not learn Identity.
4. Tests, one owning proof per behaviour: in `incidents.rs` tests, the factored settle keeps the three existing
   cases (no weakening). In `land_push_catch_up.rs`: a pending Land chain of a dead writer is settled and the
   catch-up lands; a live writer's pending chain refuses with its code and nothing is settled. One wiring proof in
   `packages/supervision/rust/tests/land.rs` that a land passes the dead-writer proof through, only if no existing
   test covers the port.
5. `docs/platform/git/spec.md`: catch-up settles a proven-dead writer's pending Land chain on its normal path;
   decision-history row citing `ds-ikrebviq4h` D2.
6. `changelog.d/261129-0800-catch-up-settles-dead-writer-land.md`: `- Fixed: a land no longer refuses on a pending
   Land left by a writer that died (for example an OOM kill); it settles that chain itself and goes on.`

## Verify

`cargo test -p fgos-git --test incidents --test land_push_catch_up` and `cargo test -p fgos-supervision --test land`
green, then `cargo test -p fgos`. Pass: the dead-writer catch-up case refuses on the base tree and lands after; the
live-writer case refuses before and after.

## Rollback

`git revert` the phase commit; catch-up refuses every pending chain again and `recover` stays the only settle.

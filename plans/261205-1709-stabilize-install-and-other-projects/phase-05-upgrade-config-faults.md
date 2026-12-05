# Phase 5: An upgraded project's runner config faults are named or quiet

Capability: `code:implement`. Row: `p-lndtbwbjjl` (faults b, c, d).

## Facts

Upgrading design-lap to rc.10 surfaced five faults. (d): the lease path stays quiet only for `unsupported-layout`
(`packages/execution/engine/src/assignment_runner/lease.rs`, about :445), so `unexpected-shape` prints on every run.
(c): `executor_family_unique` (`packages/execution/rust/src/checks.rs`, about :640) gives no useful message for a legacy
executor. (b): how invocation lists merge across config levels (`packages/execution/rust/src/executor_config.rs`) is
written nowhere in `docs/platform/config/spec.md`. (a) and (e) need a design-lap session.

## Files

`packages/execution/engine/src/assignment_runner/lease.rs`, `packages/execution/engine/tests/assignment_runner.rs`,
`packages/execution/rust/src/checks.rs`, `docs/platform/config/spec.md`.

## Steps

1. `unexpected-shape` is reported once per account and run, not on every launch. Test.
2. `executor_family_unique` names the legacy executor and the key that replaces it. Test inline.
3. The config spec states the merge rule for invocation lists as `executor_config.rs` implements it (read, not changed).

## Verify

`cargo test -p fgos-execution-engine --test assignment_runner` and `cargo test -p fgos-execution checks` pass.

## Rollback

Revert the phase commit.

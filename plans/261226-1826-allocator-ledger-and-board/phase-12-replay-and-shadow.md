# Phase 12: Trying a policy: replay and shadow

Capability: `code:implement`. Decisions: D21. Criterion 34.

## Inputs
- `allocation-snapshot.v1.json`; phase 4's `policy.rs`; phase 7's snapshot store.

## Files
`packages/supervision/**`, `apps/fgos/Cargo.toml`, `apps/fgos/src/**`, `apps/fgos/tests/**`, the command manifest and routes, the
head permission table and its test, `packages/distribution/contracts/doctor-registry.v1.json`, `test/rust-host/**`.

## Steps
1. Add `fgos supervisor replay [--snapshot <digest> | --last N] [--item-policy P] [--machine-policy P]`: run the core on
   recorded snapshots and print where the answers differ. It writes nothing.
2. With a shadow policy named in the config, run it on the same snapshot after the real decision and record its answer apart;
   no reader of the ledger sees it. An error or a slow answer in shadow changes nothing real.
3. Record policy name, version and snapshot digest on each decision. A replay of a snapshot no longer kept says so.
4. Refuse an unknown policy name when the config is read, naming the known ones; the default stays in charge.
5. Add one read-only doctor row pointing at the board when a policy fell back. It warns and never fails.
6. Ship one second item policy for the test build only through the test's own registration, not as a config choice.

## Verify
`cargo test -p fgos --test allocator_shadow`, `cargo test -p fgos-supervision allocator_policy`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: a recorded decision replayed gives the same bytes; with a shadow
policy that always disagrees, the ledger equals the one without it.

## Rollback
Revert.

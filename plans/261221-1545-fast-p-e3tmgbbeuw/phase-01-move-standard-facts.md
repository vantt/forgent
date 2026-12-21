# Phase 1: Move the standard facts to Rust

Landed in `07a7688bcc`.

## Files this phase may write

`packages/config/rust/tests/golden_standard.rs` and the five Node test files named in the plan footprint.

## Steps

1. Carry the reviewed work of the withdrawn plan onto current main.
2. Update the Rust expectations to what main now declares: the confined claude grant and the `choice-model` capability.
3. Keep the Node assertions main changed only where the standard does not own them.

## Verify

`cargo test -p fgos-config --test all golden_standard`, `cargo fmt --all -- --check`, and `npm test -- test/runner/dispatch.test.mjs test/setup/capability-catalog-doctrine.test.mjs` pass.

## Rollback

Revert the land commit.

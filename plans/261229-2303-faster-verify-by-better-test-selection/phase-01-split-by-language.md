# Phase 1: split code and tests by language

Capability: `code:implement`. Prepares D20 and P12. Code and tests only move; nothing behaves differently.

## Inputs

- `domains/coding/rust/src/test/`, `tests/test_run.rs`, `tests/test_cargo_adapter.rs`, `tests/all.rs`.

## Files

`domains/coding/rust/**`, `scripts/lib/git-one-door-declarations.v1.json`.

## Steps

1. Move `cargo.rs` and the Cargo half of `run.rs` (child, stderr and libtest reading, JUnit path, compile cache) to
   `test/adapters/rust/`; move `node.rs` and the Node half to `test/adapters/node/`. The loop, seats and metrics stay in
   `run.rs`.
2. Split `test_run.rs` and `test_cargo_adapter.rs` into `tests/rust_adapter.rs`, `tests/node_adapter.rs` and what tests the
   loop. Every test keeps its name and assertions.
3. Declare all test files the later phases use in `tests/all.rs`: also `declared_adapter.rs`, `results.rs`, `selection.rs`,
   `limits.rs`, `sample_projects.rs`.
4. Correct the moved paths in `git-one-door-declarations.v1.json` by hand, then run
   `node scripts/git-one-door-scan.mjs --root .`: zero undeclared sites, no stale entry.

## Verification

`cargo test -p fgos-coding`, `node --test test/setup/git-mutation-census.test.mjs`, then `fgos coding test run --base <plan branch>`. Pass: green, with the same
number of tests as at the branch point.

## Rollback

Revert the phase merge, later phases first.

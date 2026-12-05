# Phase 9: A land that breaks a Rust test is refused

Capability: `code:implement`. Row: `p-sejldapfcy`. Depends on phase 8 (`.fgos/config.yaml`). Waits on q-4xaqvkcthy
(protected `land` key).

## Facts

A plan's land gates run `cargo fmt` but no `cargo test`, so a Rust test can break main unseen until the full release
check. The land gate renderer in `packages/supervision/rust/src/land.rs` (about :1382) has a `{tests}` placeholder and a
configurable `CARGO_TARGET_DIR` (`b5b2e09e29`); `.fgos/config.yaml` `land.gates` is protected.

## Files

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`, `.fgos/config.yaml`.

## Steps (on q-4xaqvkcthy A; on B nothing, and the row stays open with the answer)

1. A `{crates}` placeholder next to `{tests}`: `-p <crate>` for each crate whose files the land changes (crate found
   from the nearest `Cargo.toml`), empty when no `.rs` changed, and the gate skipped then.
2. One `land.gates` entry `cargo test {crates}` on the shared warm target.
3. Tests in `land.rs`: a land changing one crate runs that crate's tests, a red test refuses the land, a land with no
   Rust change runs none.

## Verify

`cargo test -p fgos-supervision --test land` passes.

## Rollback

Revert the phase commit.

# Phase 9: A land that breaks a Rust test is refused

Done: the code landed (74d0aece41) and `packages/supervision/rust/tests/land.rs` proves criterion 9 (`a_red_crate_test_refuses_the_land_and_publishes_nothing`). This repository turns the gate on with the owner's own `land.gates` write (`cargo test {crates}`, q-ki6mjsjhzi A, q-u2iwvx2cct A); p-sejldapfcy stays open until that write lands.

Capability: `code:implement`. Row: `p-sejldapfcy`. Depends on phase 8 (`.fgos/config.yaml`). Owner answered
q-4xaqvkcthy A on 2026-12-05 (protected `land` key).

## Facts

A plan's land gates run `cargo fmt` but no `cargo test`, so a Rust test can break main unseen until the full release
check. The land gate renderer in `packages/supervision/rust/src/land.rs` (about :1382) has a `{tests}` placeholder and a
configurable `CARGO_TARGET_DIR` (`b5b2e09e29`); `.fgos/config.yaml` `land.gates` is protected.

## Files

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`, `.fgos/config.yaml`.

## Steps

1. A `{crates}` placeholder next to `{tests}`: `-p <crate>` for each crate whose files the land changes (crate found
   from the nearest `Cargo.toml`), empty when no `.rs` changed, and the gate skipped then.
2. One `land.gates` entry `cargo test {crates}` on the shared warm target.
3. Tests in `land.rs`: a land changing one crate runs that crate's tests, a red test refuses the land, a land with no
   Rust change runs none.

## Verify

`cargo test -p fgos-supervision --test land` passes.

## Rollback

Revert the phase commit.

# Phase 2 — Cargo adapter

> Re-plan 261217: as written. Test files are `#[path]` modules of `tests/all.rs` (`autotests = false`); the fixture workspace is built in a temp dir by the test (a committed fixture would get a `Cargo.lock` written by `cargo metadata`).

Wave 1. Depends on Plan 2 landed (crate exists). One implementer. Pure module plus one process test.

## Context links
- `scripts/test-affected.mjs:34-85` (`workspaceCrates`, `affectedCrates`, `rustReach`)
- `scripts/lib/test-deps.mjs:33-37,151-165,227-262` (`RUST_SOURCE_*`, `isRustSource`, `changedCrateDirs`, `CRATE_TEST_DIRS`)
- After Plan 2 phase 4, `RUST_SOURCE_PREFIXES` also holds `domains/`.

## Requirements
1. `domains/coding/rust/src/test/cargo.rs` with the contract items of plan.md (`Crate`, `workspace_crates`,
   `source_prefixes`, `is_rust_source`, `changed_crate_dirs`, `affected_crates`, `rust_reach`).
2. `workspace_crates(root)`: run `cargo metadata --format-version 1 --no-deps --offline` (cwd `root`, no shell,
   output cap 256 MiB like today); crate `dir` relative to `root` with `/`; `deps` = workspace members among normal +
   build dependencies, `dev_deps` = among dev dependencies, both deduplicated. Error → `Err(<first line>)`.
3. Adapter off: no `Cargo.toml` at `root` → `rust_reach` answers `no Rust workspace` with empty crates and never runs
   cargo. (New generic case; fgOS always has one.)
4. <!-- Updated: Red Team 2026-12-15 --> `source_prefixes(crates)`: the distinct first path segment of every crate dir with a trailing `/` (no config
   key, red team R15). `rust_reach` reads the graph first (one `cargo metadata --offline`, sub-second), then checks
   `paths.some(is_rust_source)`. Intended difference from Node: a top-level directory that holds no crate
   (`components/` today) is no longer a Rust prefix, so a change there no longer widens to `cargo test --workspace`;
   the parity harness classes exactly this case as `intended` (plan.md "Parity strategy").
5. Exact texts (parity): `no Rust source changed`; `a workspace manifest or an unowned Rust path changed`;
   `{n} crate(s) rebuilt, {m} with tests to run`; `crate graph unreadable ({first line})`.
6. `is_other_workspace(dir)` = `<root>/<dir>/Cargo.lock` exists (the gateway rule).

## Owned files
- Create: `domains/coding/rust/src/test/cargo.rs` (with `#[cfg(test)] mod tests`),
  `domains/coding/rust/tests/test_cargo_adapter.rs`, `domains/coding/rust/tests/fixtures/cargo-workspace/**`
  (three tiny crates: `a` (lib), `b` (depends on `a`), `c` (dev-depends on `a`), plus a sub-dir with its own `Cargo.lock`).

## Tests (owning proofs; titles from phase 1 rows B10-B13)
- Unit: `a_crate_change_reaches_linking_artifacts_and_dev_dependent_tests`, `a_change_only_under_tests_benches_examples_is_test_only`,
  `package_root_other_workspace_and_unowned_paths`, `prefixes_are_the_first_segments_of_crate_dirs_and_a_crateless_dir_is_not_rust`.
- Process: `a_fixture_workspace_reads_into_crates_with_deps_and_dev_deps` (runs real `cargo metadata --offline` on the fixture).

## Verify
```bash
# locally add `pub mod test { pub mod cargo; }` to lib.rs to compile alone; do not commit that line (phase 9 owns lib.rs)
cargo test -p fgos-coding cargo::
cargo test -p fgos-coding --test test_cargo_adapter
```

## Done when
- Rows B10-B13 have their Rust owners green; no file outside the owned list changed.

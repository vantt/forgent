# Phase 08 result: supervision clippy

Status: DONE (workspace clippy still red from packages/git, out of scope)

- `cargo clippy -p fgos-supervision --all-targets --no-deps -- -D warnings`: 0 errors. Without `--no-deps` it stops in `fgos-git` (below).
- Fixed in packages/supervision/rust by clippy autofix (collapsible ifs, redundant closures and similar; tests/land.rs and tests/queue.rs also touched), a manual `needless_range_loop` fix in `portfolio.rs`, and `cargo fmt`. No test assertion changed.
- Two allows, each with a one-line reason: `result_large_err` + `large_enum_variant` in `src/land.rs` (LandRefusal is the public by-value error; 63 sites), and `result_large_err` in `tests/land.rs`.
- Cosmetics: `write_pending_widens` doc now says the land must name the plan's `plan.md`; Cargo.toml `={ path` entries now `= { path`.
- `cargo test -p fgos-supervision`: all suites pass. `cargo fmt --all --check`: clean.

## CI workspace clippy (.github/workflows/ci.yml:415)
It was red before and stays red: `cargo clippy --locked --workspace --all-targets -- -D warnings` fails in `fgos-git` with 3 errors, outside this write scope (needsWrites):
- packages/git/rust/src/driver.rs:501 `trusted_root` never used (dead code)
- packages/git/rust/src/driver.rs:327 collapsible `if` (clippy::collapsible_if)
- packages/git/rust/src/publication.rs:346 redundant closure `|h| fgos_holder_lock::BorrowedHandle::new(h)`

Argv showing them: `cargo clippy -p fgos-supervision --all-targets -- -D warnings`.

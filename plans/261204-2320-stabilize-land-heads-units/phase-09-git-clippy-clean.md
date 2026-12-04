# Phase 9: Workspace clippy is clean on fgos-git

Capability: `code:implement`. Row: `p-grigol6jzj`.

## Facts

`cargo clippy -p fgos-git --all-targets --no-deps -- -D warnings` fails on main: `packages/git/rust/src/driver.rs:501`
`trusted_root` is dead (its only caller is the test at :3626-3628; real callers use `trusted_root_at`, :452);
`driver.rs:327` collapsible `if`; `packages/git/rust/src/publication.rs:346` redundant closure.

## Steps

1. Remove `trusted_root` and point its test at `trusted_root_at`; collapse the `if`; replace the closure with
   `fgos_holder_lock::BorrowedHandle::new`. No behaviour change.
2. Run the CI step `cargo clippy --locked --workspace --all-targets -- -D warnings`. Lints in other crates that are lint
   only and outside every running plan's footprint are fixed here only if the crate's files are added to this phase by
   the planner first; otherwise each crate is named in the report and the lead asks the secretary for a row.

## Verify

`cargo clippy -p fgos-git --all-targets --no-deps -- -D warnings` clean; `cargo test -p fgos-git` passes.

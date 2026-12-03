# Phase 11: The driver says where time went

Capability: `code:implement`. Wave 3, after phases 8 (`driver.rs`) and 10 (supervision tests). Rows: `p-7ww4jlg745`,
`p-5pdhc3hexl`, `p-jjusaqtge3`, and the `driver.rs` test-fixture part of `p-yp3akvwsvx`.

## Inputs

- `plan.md` Outcome 11, criteria 11 and 12; the four rows (Done when).
- `packages/git/rust/src/driver.rs`:
  - `git-timeout` at 171 and 1418-1423 carries only `start.elapsed()`;
  - the invoke loop (1394-1430);
  - `static GIT: OnceLock` (22), filled from `PATH` in `build()` (298-307);
  - `git-spawn-failed` at 1401, and the containment select (about 312);
  - the temp fixture at about 3040, and the timeout test at about 4306.
- `packages/git/rust/src/inspect.rs` (the read-only inspect call under load).
- Tests that change `PATH`: `packages/git/rust/tests/{sequence,head_switch,ssh_transport,head_in_listing,publication_children}.rs`
  and the supervision land tests (`rg -n 'PATH' packages/supervision/rust/tests`).
- `packages/identity/rust/tests/mint.rs:137,230`; the macOS leg `.github/workflows/holder-lock-cross-platform.yml:58`.
- `scripts/build-rust-distribution.mjs` (the staging directory a failed release build leaves).

## Files it may write

`packages/git/rust/src/driver.rs`, `packages/git/rust/src/inspect.rs`, `packages/git/rust/tests/sequence.rs`,
`packages/git/rust/tests/head_switch.rs`, `packages/git/rust/tests/ssh_transport.rs`,
`packages/git/rust/tests/head_in_listing.rs`, `packages/git/rust/tests/publication_children.rs`,
`packages/supervision/rust/tests/**`, `packages/identity/rust/tests/mint.rs`, `scripts/build-rust-distribution.mjs`,
and its report.

## Steps

1. Time each step of an invocation (lock wait, spawn, Git run), and carry those times and the step that ran out of
   time in the `git-timeout` refusal. Reproduce a slow step in a test and show the read either finishes or refuses by
   name. Fix the measured cause; never only raise the deadline.
2. Give the driver its Git program per driver: a builder field that defaults to the `PATH` lookup. Move every test off
   `set_var("PATH")`.
3. Root the `driver.rs` temp fixture under a guarded directory, as phase 2 does for `invocation_root.rs`.
4. Diagnose the macOS `git-spawn-failed` from the macOS leg's CI log. Fix it, or put the named cause in an
   `#[ignore = "..."]` reason on the two `mint.rs` tests.
5. Make a failed release build remove its staging directory, or make the next attempt's refusal name how to clear it.

## Verify

`cargo test -p fgos-git -p fgos-supervision -p fgos-identity`; `rg -n 'set_var\("PATH"' packages/git/rust/tests
packages/supervision/rust/tests` is empty. Pass condition: criteria 11 and 12.

## Rollback

Revert the phase's merge commit.

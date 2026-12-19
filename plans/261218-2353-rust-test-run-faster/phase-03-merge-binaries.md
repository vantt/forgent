# Phase 3: Merge test binaries with no state reason to be apart

## Inputs
- `packages/supervision/rust/Cargo.toml` and `tests/all.rs` (apart: fast_lane, portfolio, wake and others, each commented "in the footprint of a running plan 261213-0816-fast-lane-and-unblocking", which is `done`).
- `packages/workflow/rust/` (8 auto binaries; no `autotests = false`, no `all.rs`; `case_state.rs` re-execs `current_exe` and stays apart).
- `packages/execution/engine/` (`confinement_policy` has the stale reason; `unit_run`, `settlement`, `transport_round` use `set_var` and stay).
- `packages/run-supervisor/rust/` (11 `[[test]]`; `head_request` is named by a workflow `--test`; most carry `required-features = ["supervise"]` and need a `#[cfg(feature = "supervise")]` module in `all.rs`).
- `test/scripts/rust-test-targets.test.mjs` (the guard), prior art `d218f347f9`.

## Files it may write
The four crates' `Cargo.toml` and `tests/` directories only.

## Steps
1. For each candidate file, grep `set_var|current_exe|set_current_dir|umask|--exact|bind(` and search `.github`, `scripts/` and `test/` for a `--test <name>` naming it; any hit keeps it apart (write the reason in its `[[test]]` comment).
2. supervision: load the candidates as modules of `tests/all.rs`, delete their `[[test]]` entries.
3. engine: same for `confinement_policy`.
4. workflow: add `autotests = false`, a `tests/all.rs` with `[[test]] name = "all"`, keep `case_state` as its own `[[test]]`.
5. run-supervisor: same for the files that pass step 1 (cfg-gated by feature where needed); replace the stale "another running plan's footprint" wording in the comment.
6. Measure `--no-run` CPU-s for the four crates with the phase 1 protocol, before (taken in phase 1) and after; record in `reports/measure-protocol.md`. No saving: revert and say so.

## Verify
`cargo test -p fgos-supervision -p fgos-workflow -p fgos-execution-engine -p fgos-run-supervisor` green; the `rust-test-targets` guard green; `fgos coding test run --base <branch point>`. Pass: criteria 4 and 5.

## Rollback
Revert the commit; Cargo.toml and tests move together.

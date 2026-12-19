# Phase 5: Critical-path report, fgos-execution and fgos-execution-engine

## Inputs
cargo timings of the 677 s run; `packages/execution/engine/tests/unit_run.rs`, `packages/execution/engine/src/unit_run/run.rs` (inline `cfg(test)` 399-3312), `launch.rs:1299`; `json!` counts (engine 1051 in src, 874 in tests).

## Files it may write
`plans/261218-2353-rust-test-run-faster/reports/critical-path.md` only.

## Steps
1. Re-run `cargo test --no-run --timings` for the two crates under the phase 1 protocol; record lib vs test-unit CPU-s and wall on the critical path.
2. Estimate the effect of moving the inline `cfg(test)` blocks to `tests/` (they compile into the lib-test unit on the path) and of replacing bulk `json!` fixtures with a fixture file, by a throw-away branch experiment; keep nothing in the tree.
3. Write go/no-go per candidate with measured CPU-s and wall; open a backlog row (`fgos backlog add --input -`) per go.

## Verify
The report exists with numbers. Pass: criterion 7 (debt-ok).

## Rollback
Nothing in the tree changes.

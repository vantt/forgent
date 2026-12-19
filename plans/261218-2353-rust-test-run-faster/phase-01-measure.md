# Phase 1: Measurement, CPU-s on the run line and one protocol

## Inputs
- `domains/coding/rust/src/test/run.rs` (cargo child ~line 505-520, run line ~530-600), `domains/coding/rust/src/test/select.rs`.
- `.fgos/runtime/test-affected-runs.jsonl` (shape of the existing line).
- `/home/vantt/.cache/forgent-cargo-target/cargo-timings/cargo-timing.html` (the 677 s run).
- `fgos coding test run --help` (the full-suite queue verb and flags).

## Files it may write
`domains/coding/rust/src/test/run.rs`, `domains/coding/rust/tests/` (the file that owns the run-line shape),
`plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md`.

## Steps
1. Add `cargoCpuSeconds` to the run line: user+sys of the cargo child tree, the getrusage(RUSAGE_CHILDREN) delta around the spawn; absent where the platform gives none.
2. Extend the existing run-line test to assert the field on a unix cargo run (one owning proof, no new file).
3. Write the protocol: `cargo test --workspace --no-run` under the full-suite queue, 3 repeats, workspace crates dirtied the same way before each (touch `fgos-process`, the 677 s case), record CPU-s (user+sys) and wall, plus the critical-path units from `--timings`; note machine load at start.
4. Run it, write the baseline table, name the owner of the number (the lead of this plan until it is done, then the runner area owner).

## Verify
Its own test plus `fgos coding test run --base <branch point>` green. Pass: criteria 1 and 2.

## Rollback
Revert the commit; the report stays as history.

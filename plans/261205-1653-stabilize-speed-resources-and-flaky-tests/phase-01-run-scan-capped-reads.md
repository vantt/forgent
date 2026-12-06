# Phase 1: The run scan reads agent-written files through a cap

Capability: `code:implement`. Row: `p-vev2ruylen`. Depends on phase 14 (`apps/fgos/tests/cli_tests.rs`).

## Facts

`read_json` (about :28-31) and `tail_log` (about :313) in `apps/fgos/src/wiring/dispatch_subs/observe.rs` read
`run.json`, `unit.json`, `receipt.json` and `stdout.log` whole, and report every read error, too-large included, as
`result_corrupt` with no reason. `packages/execution/.../run_result/reader.rs` already reads a run result with a 1 MiB
cap.

## Files

`apps/fgos/src/wiring/dispatch_subs/observe.rs`, `apps/fgos/tests/cli_tests.rs`.

## Steps

1. `read_json` reads through the same capped read as `run_result/reader.rs` (reuse it, no copy); an over-cap file is
   reported with a named `too-large` reason, distinct from corrupt.
2. `tail_log` reads only the tail of `stdout.log` (seek from the end) instead of the whole file.
3. Tests near `dispatch_inspect_maps_each_selector…`: an over-cap `run.json` reads as too-large; a large `stdout.log`
   gives its tail.

## Verify

`cargo test -p fgos --test cli_tests dispatch_inspect` passes; the new cases fail on the old code.

## Rollback

Revert the phase commit.

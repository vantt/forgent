# Phase 6: apps/fgos lib split spike

## Inputs
`apps/fgos/` (the 8 test files that `#[path]`-include src modules: `tests/all.rs:9`, `portfolio.rs:5`, `backlog_door.rs:8-18`, `backlog_add.rs:12-25`, `backlog_checkpoint.rs:20-36`, `session_write_publish.rs:15-31`, `migrate_portfolio.rs:7`, `portfolio_check.rs:3`). Touch list of a real move: `scripts/git/p-release-checks.sh:51` (`--bin fgos doctor::` to `--lib`), `crate::active_payload_root` (main.rs:217, 20 uses), `crate::exit_codes`, `.fgos/config.yaml:547`, `core/config-standard`, the no-node-from-native-packaging authority count, `domains/coding/rust/src/test/cargo.rs:327`, `test/cli/first-run-guide.test.mjs:21`, `test/cli/exit-code-table.test.mjs:25`.

## Files it may write
`plans/261218-2353-rust-test-run-faster/reports/spike-fgos-lib-split.md` only; the experiment lives on a throw-away branch.

## Steps
1. On a throw-away branch move one module set into a lib and measure `--no-run` CPU-s and wall with the protocol. Estimate to beat: 250-350 CPU-s (about 3%) and about 0 wall, because the `fgos` bin (198 s) and its test unit (222 s) still compile the whole source.
2. Write the go/no-go with the threshold 400 CPU-s and the touch list above; the move itself is a new backlog row.

## Verify
The report exists. Pass: criterion 8 (debt-ok).

## Rollback
Delete the throw-away branch.

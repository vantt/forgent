# Phase 14: Tests leave no temp fixture trees behind

Capability: `code:implement`. Row: `p-fa33vwklcm`. Runs first by the owner's order of 2026-12-06 07:27 (RAM).

## Facts

- At 01:48 on 2026-12-06 available RAM was 1.9 GB with swap full. `/tmp` is tmpfs, and `/tmp/r` (the release checks'
  `TMPDIR`) held 63 854 leftover entries, 6.6 GB in all. The largest groups were:
  - `fgos_test_dev_manifest_*` (3415), from `apps/fgos/tests/cli_tests.rs:98`;
  - `fgos-identity-signing-*` (1840), from `packages/identity/rust/tests/signing.rs:16`;
  - `fgos-identity-shared-*` (1794), from `packages/identity/rust/tests/shared.rs:27`;
  - `fgos-gateway-control-*` (1776), from `apps/fgos/src/wiring/gateway_control.rs:932` (test code);
  - `fgos-settlement-settle-*` (1728) and `fgos-transport-run-*` (1242), from the shared git test helper `scratch()`
    (`packages/git/rust/src/invocation_root.rs:393`). It removes a stale tree first but never removes its own.
  - gcc `cc*.o` temp files from builds.
- Two more helpers have the same shape: `packages/distribution/rust/src/test_scratch.rs:35` and
  `apps/fgos/tests/portfolio_check.rs:17`.
- Moving the release checks' `TMPDIR` to disk is phase 8 (p-q7rjys3wgu). This phase removes the leak itself.

## Files

`packages/git/rust/src/invocation_root.rs`, `packages/distribution/rust/src/test_scratch.rs`,
`apps/fgos/tests/cli_tests.rs`, `apps/fgos/tests/portfolio_check.rs`, `apps/fgos/src/wiring/gateway_control.rs`,
`packages/identity/rust/tests/signing.rs`, `packages/identity/rust/tests/shared.rs`, `scripts/run-tests.mjs`,
`test/scripts/run-tests.test.mjs`.

## Steps

1. Each listed helper hands back a guard that removes its tree when the test ends, passed or failed. Callers keep
   reading a path. A caller that has to change is a widening through `fgos supervisor widen`.
2. `scripts/run-tests.mjs` gives each run one temp root under its `TMPDIR` and points every child's `TMPDIR` at it. It
   removes that root when the run ends, so a crashed test and the compiler's `cc*.o` files go with it.
3. Measure `/tmp/r` (entry count and size) before and after one full `npm test` and one `cargo test --workspace`, and
   write both numbers in the phase report. Any fixture group still growing gets the same guard: name it, then widen.

## Verify

- `cargo test -p fgos-git -p fgos-identity -p fgos-distribution` passes.
- `cargo test -p fgos --test cli_tests --test portfolio_check` passes.
- `node --test test/scripts/run-tests.test.mjs` shows a run's temp root removed after a child fails.
- The before and after counts are in `reports/phase-14-temp-fixtures.md`, and the after count is no larger than the
  before count.

## Rollback

Revert the phase commit.

# Phase 11: Name the tests the full gate loses

Capability: `code:review` (reports only; runs the gate through a host step). Row: `p-llul5d2tzw`. Acceptance criterion 8
(first half). Depends on phases 3, 4 and 5, so a stray path, an environment variable or a `/tmp` leak is not named as a flake.

## Inputs

- The failures listed in the row: npm tests 1513 (holder-lock, a 2000 ms kill wait: `ROUTE_CALL_TIMEOUT_MS = 2000`,
  `src/holder-lock/driver.mjs`, `test/holder-lock/kill-wait.test.mjs`), 2497 and 3893 (named only by number), the cargo
  test `an_interrupt_of_the_host_ends_the_bridge_child` (`apps/fgos/tests/cli_tests.rs`), `mailbox_*` tests that report
  `ssh-keygen is not installed or not on PATH` (`apps/fgos/tests/mailbox_routes.rs`, `packages/identity/rust/tests/signing.rs:451`),
  and the run-tests temp-dir leak ERROR (`scripts/run-tests.mjs` line about 969).
- Residual rows folded in by the row: `p-lkankv25yz`, `p-k4tf5aerpc`, `p-wwegrs5c6e`, `p-vqwpkam4be`.
- Gate logs already kept: `.fgos/runtime/land/logs/*.log`, release ticket logs under `.fgos/runtime`, and
  `test/suite-baseline.json` for the numbering of a test.

## Footprint

`plans/261208-1153-land-gate-blockers-group1/reports/flaky-tests-named.md` (read-only otherwise).

## Steps

1. Map each number to a test name, file and failure line from the logs already on disk, before running anything. Numbers
   2497 and 3893 are matched by replaying the TAP numbering from `test/suite-baseline.json` and the kept logs.
2. For `mailbox_*`: find out why `ssh-keygen` is "missing" under load (PATH rewritten by a fixture, spawn failing with a
   resource error mapped to "not installed", or the binary truly absent in a scope) from the spawn's error kind.
3. Only for failures the logs cannot explain, request one full `fgos release check --worktree <path>` on an idle machine
   (host step; the lead raises coordination-help so no other gate runs) and read its log.
4. Write one table: test, file, load-sensitive cause, evidence line, the owning file for the fix, and whether the fix is
   production code, fixture or a bound (a timeout with the measured load). Name each test once.

## Verify

The report names every failure of the row with a log line as evidence and an owning file; a failure that cannot be
reproduced or named is listed with the attempts made. `git diff --stat` shows only the report.

## Rollback

Delete the report.

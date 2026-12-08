# Phase 13: Fix or bound each named flaky test

Capability: `code:implement`. Row: `p-llul5d2tzw`. Acceptance criterion 8 (second half). Depends on phase 11.

## Inputs

- `reports/flaky-tests-named.md` from phase 11: the table of test, file, cause, evidence and owning file. Work only the
  rows of that table; a test it did not name is not touched.
- The likely owners, to be confirmed by the table: `test/holder-lock/**` and `src/holder-lock/driver.mjs` (the 2000 ms
  route-call timeout under load), `apps/fgos/tests/cli_tests.rs` (`an_interrupt_of_the_host_ends_the_bridge_child`),
  `apps/fgos/tests/mailbox_routes.rs` (`ssh-keygen` spawn), `test/scripts/mailbox-live-confined.test.mjs` (two heads
  sharing one record; a pid left behind), `scripts/run-tests.mjs` (temp-dir leak ERROR).
- Design principle 8 (one proof) and the rule in the speed plan's closing report: a bound is a measured number with the
  load it was measured under, never a larger sleep.

## Footprint

`test/holder-lock/**`, `src/holder-lock/driver.mjs`, `apps/fgos/tests/cli_tests.rs`, `apps/fgos/tests/mailbox_routes.rs`,
`test/scripts/mailbox-live-confined.test.mjs`, `scripts/run-tests.mjs`,
`plans/261208-1153-land-gate-blockers-group1/reports/gate-twice-green.md`,
`changelog.d/261208-1153-land-gate-blockers-flaky-tests.md`. A file the table names outside this list is widened with
`fgos supervisor widen` before it is written.

## Steps

1. For each row of the table, fix at the cause the table proves, in this order of preference: production code that
   waits on a fact instead of a time (a process exit, a lock release) over a fixture that isolates the test from the
   machine over a measured bound. Each fix is its own commit with the reproducing load named (the stress door:
   `node scripts/stress-test-files.mjs <file>`) and a before/after count of failures in N runs under that load.
2. Never skip, weaken or env-gate a test (Definition of Done question 5). A test that cannot be made stable is
   reported, not hidden.
3. When every row is done, run the gate twice in a row on an idle machine (host step: `fgos release check --worktree
   <path>`, the lead raising coordination-help for an idle machine) and record both ticket ids and the result in
   `reports/gate-twice-green.md`. A red second run names its failing test and returns to step 1.
4. Changelog fragment only if a production behaviour changed.

## Verify

Owning proofs: each fixed test is its own proof (named in the table); the gate result is in the report. Run the
narrowest first (`node --test <file>` or the one cargo test) under the stress door, then the full gate.

## Rollback

Revert the commit of the fix that regresses; the other fixes stand.

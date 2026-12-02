# Phase 3: Leftovers reaped

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-2pv5c5o25g`, plus the secretary's new row for
`fgos-test-run-*` directories filling `/tmp`.

## Inputs

- `plan.md` Outcome 4, criterion 4.
- The row under `plans/backlog/`; the new row (its id once landed); tally rows 2026-12-01 22:13 and 2026-12-02 17:10;
  `plans/reports/supervisor-261201-2148-wake-drain.md` (308 tests failed on `Disk quota exceeded` in
  `/tmp/r/fgos-test-run-*`).
- `packages/run-supervisor/rust/src/head_request.rs`: `reap_leftovers` (about 2184), `reap_release_checkouts` (about
  2406), the ambiguous two-ticket case (about 2451); `tests/head_request.rs`.
- `apps/fgos/src/wiring/git_incidents.rs` (where `fgos git recover` reaps) and
  `apps/fgos/tests/git_recover_confirm_dead.rs`.
- `scripts/run-tests.mjs` (the `fgos-test-run-` temp at about 519, the watchdog `cleanDirs`, `KEEP_TMP_ENV`),
  `scripts/test-select-coverage-map.mjs:261`, `test/scripts/run-tests.test.mjs`.

## Files it may write

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`apps/fgos/src/wiring/git_incidents.rs`, `apps/fgos/tests/git_recover_confirm_dead.rs`, `scripts/run-tests.mjs`,
`scripts/test-select-coverage-map.mjs`, `test/scripts/run-tests.test.mjs`, and its report.

## Steps

1. Settle every running release ticket whose runner is dead, including the two-tickets-one-checkout case. Name in
   the reap result every ticket it skips (no runner field, unknown verdict), with the reason.
2. Make `fgos git recover` call the same reaper for every linked worktree of the project, not only the main checkout.
3. Make recover take the same per-checkout guard a gate-start reaper takes, so the two never race over one checkout.
4. Test runs: remove the run's `fgos-test-run-*` directory on every exit path the runner controls. At start, sweep
   `fgos-test-run-*` directories whose owning run is dead. Record the owner (pid and start time through the process
   door) in a marker file in the directory, and never remove a live run's directory. Apply the same rule to
   `test-select-coverage-map.mjs`'s temp root.

## Verify

`cargo test -p fgos-run-supervisor --test head_request`; `cargo test -p fgos --test git_recover_confirm_dead`;
`node --test test/scripts/run-tests.test.mjs`. Pass condition: criterion 4.

## Rollback

Revert the phase's merge commit.

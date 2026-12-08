# Phase 1: loop test split and load-proof fixtures

Parked: split landed (db92eaade7); the per-file timing and the git-spawn-failed reproduction under load need an unconfined seat (the lead seat is confined); lifts: q-7ecqswecdn (an unconfined lead:SUPERVISOR seat on fg-server2).

Rows: p-xzc4voe4zh (split/cut half), p-lkankv25yz (driver-loop scout case), p-llul5d2tzw (temp-dir leak ERROR).

## Inputs

- `test/runner/loop.test.mjs` (3757 lines, 94 cases), `test/runner/loop-worker-fixture.helper.mjs`,
  `test/runner/loop-rununit.test.mjs`, `test/runner/anti-loop.test.mjs` (existing split precedent).
- `scripts/run-tests.mjs` (per-file 600 s watchdog, temp-dir leak report) and `test/helpers/process-tmp-root.mjs`
  (a file must import it first so a killed file's tree is reaped) — read only.
- Evidence: release logs c-3840904 and c-4157250 (supervisor, 603 s / 602 s, 72 of 94 cases), c-9788 (lead 1853,
  `loop.test.mjs:2204` fails `event-store-io: Git: git-spawn-failed` after 26.8 s), all under
  `.fgos/runtime/head-tickets/` on fg-server2.

## Footprint

`test/runner/loop.test.mjs`, `test/runner/loop-worker-fixture.helper.mjs`, `test/runner/loop/**` (new directory for
the split files; `scripts/run-tests.mjs` discovers `*.test.mjs` recursively). Do not touch `loop-rununit.test.mjs`
or other `test/runner/` files: phase 6 owns `test/runner/dispatch.test.mjs`.

## Steps

1. Time every case alone: `node --test --test-reporter=spec test/runner/loop.test.mjs` and record the 20 slowest
   with durations in `reports/phase-01-loop.md`.
2. Find why `fgos-loop-test-exec-*`, `-repo-*`, `-wt-*` trees are left when the watchdog kills the file: check the
   file imports `test/helpers/process-tmp-root.mjs` first and that every fixture dir is created under that root.
   Fix so a killed file leaves nothing the runner reports.
3. Reproduce the `git-spawn-failed` under load: run the file with `--test-concurrency=6` while
   `cargo test --workspace` runs beside it; read the spawn error's errno (EAGAIN / EMFILE / ENOENT). Fix the
   cause in the fixture (for example a fixture that leaks child processes or descriptors, or spawns git through a
   PATH it deletes). If the cause is in production code outside this footprint, record it in `needsWrites` and
   the report; do not paper over it with a retry or longer timeout.
4. Cut each slow case's own cost first (shared fixture repos built once per file, no sleeps standing in for
   waits). Then split the file by topic (startup reap, anti-loop, live log, breaker, scout routing, ...) into
   `test/runner/loop/<topic>.test.mjs` so each runs alone under 300 s. Move cases verbatim; the case count across
   files stays at least 94. A deleted case names the test that owns its behaviour in the commit message.
5. Re-run `node scripts/run-tests.mjs test/runner/loop.test.mjs test/runner/loop/*.test.mjs` twice and once with `--test-concurrency=6`
   beside a `cargo test --workspace`; record times and leak lines in the report.

## Verify

`node scripts/run-tests.mjs test/runner/loop.test.mjs test/runner/loop/*.test.mjs` exits 0, every file under 300 s alone, no temp-dir leak
reported, case count >= 94 (`node scripts/test-proof-inventory.mjs --duplicates` shows no new duplicate titles).

## Rollback

Revert the phase's commits; `loop.test.mjs` returns whole.

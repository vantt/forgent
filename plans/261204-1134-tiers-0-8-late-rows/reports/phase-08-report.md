# Phase 8 report: leftover-check regression in run-tests.test.mjs

## Fixed
`runSelectedTests points the child at a fresh per-run temp dir ...` (test/scripts/run-tests.test.mjs ~481) wrote a leftover entry
into the run temp root and expected status 0. The leftover check (phase 7) correctly fails such a run. The test now:
- leaks `fgos-leaked-abc123` and expects status 1, `result.tempLeftovers` equal to `{ 'fgos-leaked-': 1 }`, and the log naming `fgos-leaked-*: 1`;
- still asserts the child's TMPDIR/TMP/TEMP point at `fgos-test-run-*` under the base, and that the per-run dir with the leaked entry is removed.

No other case was broken by the phase-7 rule. scripts/run-tests.mjs is unchanged.

## Remaining failures (`node scripts/run-tests.mjs test/scripts/run-tests.test.mjs`: 70 pass, 4 fail)
- 49 `runSelectedTests gives the suite a fixture root ...` and 72/73/74 (gate killed by SIGTERM/SIGINT/SIGHUP): `EROFS: read-only file system, mkdtemp '/var/tmp/fgos-test-fixtures-XXXXXX'`.
  The runner's fixture-root creation (scripts/run-tests.mjs:710) catches the error and sets no root, so test 49 sees an undefined `FGOS_TEST_FIXTURE_ROOT`; 72-74 mkdtemp under /var/tmp directly. Sandbox limitation, unrelated to phase 7 or 8.
  Not run against an unmodified base; the code paths involved are untouched by this change.

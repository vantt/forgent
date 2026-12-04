# Phase 12 fix C: run-tests.test.mjs 'a test file that exits after its first case...' (vanishedCases empty)

## Cause
Not found. The failure does not reproduce in this worktree (HEAD contains 9a31b35103, ce13e9fd46 and c71addd86b).

Evidence that the two other-plan commits are not on the count path:
- `git show ce13e9fd46 c71addd86b -- scripts/run-tests.mjs` touches only `runChosenTests` and `readsReleaseOutputDir` (decides whether to build release artifacts before a chosen run). Neither changes `buildTestArgv` (the `--test-reporter` of `caseCountReporter`), `runSelectedTests` (`CASE_COUNT_LOG_ENV` set on `childEnv`, `vanishedCases(...)` read) or the reporter.
- `runTests`, which the failing case drives, never calls `runChosenTests`.

## Fix
None made: changing the runner without a reproduced cause would be a guess. `scripts/run-tests.mjs` and the test are unchanged.

## Proof
- `node scripts/run-tests.mjs test/scripts/run-tests.test.mjs`: the case passes (ok 19); 71 pass, 4 fail. Failures 50, 73, 74, 75 are all `EROFS ... mkdtemp '/var/tmp/fgos-test-fixtures-XXXXXX'` (read-only /var/tmp in the sandbox; cargo is also absent: "failed to ensure host binary: cargo ENOENT").
- `node --test --test-name-pattern="exits after its first case" test/scripts/run-tests.test.mjs`: pass.

## Open
The gate failure must come from something present only in the full gate (inherited outer FGOS_TEST_* env, load, or a count log that could not be written: the reporter skips silently on a write error and `vanishedCases` then returns `[]`). Needs a host re-run of the full gate keeping fixtures (`FGOS_KEEP_TEST_FIXTURES=1`) to see whether `case-counts.json` exists in the inner run temp dir.

## Follow-up: diagnostics and reporter import check
- Test change (`test/scripts/run-tests.test.mjs`, same assertions): the driver now collects the runner's log lines (`log: (m) => lines.push(m)`), runs the inner run with `FGOS_TEST_KEEP_TMP=1`, reads the kept `case-counts.json` (existence and content), removes the kept dir, and prints `{status, vanishedCases, lines, keptDir, countLog}`. All five asserts carry that JSON plus the driver's stderr as their message, so a gate failure shows whether the count log existed and what it held.
- Reporter import check: importing `scripts/run-tests.mjs` (the `--test-reporter` module) evaluates no heavy top-level code. `src/native/door.mjs`, `process-identity.mjs`, `stop-processes-inside.mjs` and `git-addon-stage.mjs` only define functions and constants; the addon is loaded only inside `loadRunnerDoor`/`ensureGitAddon`, called from `runTests` paths, and the CLI block is behind `isMainModule`. `import('./scripts/run-tests.mjs')` succeeds standalone. So the import cannot throw `git-addon-unavailable: digest mismatch` in the reporter process; no change to `scripts/run-tests.mjs` was needed or made.
- Proof: `node scripts/run-tests.mjs test/scripts/run-tests.test.mjs`: case 19 passes; 71 pass, 4 fail (the same sandbox EROFS/cargo failures).

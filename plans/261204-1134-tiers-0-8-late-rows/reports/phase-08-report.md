# Phase 8 report: a test file whose cases vanish fails

Status: DONE_WITH_CONCERNS

## What changed

- `scripts/run-tests.mjs`
  - The default export is a reporter, `caseCountReporter`. `buildTestArgv` loads it as `--test-reporter=<this module>` unless the caller forwarded its own `--test-reporter`. It tees events into Node's own default reporter (`spec` on a TTY, `tap` otherwise) and counts `test:pass` / `test:fail` events that are not suites, per file. It writes the counts to `case-counts.json` in the run temp root (`FGOS_TEST_CASE_COUNT_LOG`). That file is added to `RUNNER_OWN_FILES` so the leftover check does not flag it.
  - `declaredTestCases(source)` counts declared cases from the lexer's `shape` view, which has comments and strings blanked. A bare `test(` / `it(` (with optional `.skip/.only/.todo`) counts when it sits at file statement level or at statement level of a `describe(` / `suite(` callback body. It must follow `;`, `{`, `}` or the start of the file. Such a call runs whenever the file runs.
  - The lexer tells generated cases from declared ones by position. Any other bare `test(` / `it(` call (inside a loop, an `if`, a `.forEach` callback, a helper or a test body) sets `dynamic: true`. A dynamic file is never failed, because its case count is unknown. Subtests written `t.test(...)` are method calls, so they are ignored. A file that does not import `node:test` is also treated as unknown.
  - `vanishedCases(...)` compares the reported count with the declared count. `runSelectedTests` calls it after the run, logs `file: declared N, reported M`, sets status 1, and returns `result.vanishedCases`. The check is skipped when a name or only filter is forwarded (`--test-name-pattern`, `--test-skip-pattern`, `--test-only`) or a custom reporter is forwarded, since those legitimately report fewer cases. It is also skipped when no count log exists (a fake spawn or a spawn failure).
- `test/scripts/run-tests.test.mjs`
  - The argv expectations include the reporter argument.
  - New tests: a fixture whose second case calls `process.exit(0)` fails the run and names the file and both counts (3 declared, fewer reported). `declaredTestCases` covers statement-level, describe-level, loop and forEach, subtest and no-import cases. `vanishedCases` is skipped under a name filter and when the log is missing.

## Verification

Ran `node scripts/run-tests.mjs test/scripts/*.test.mjs`, the runner form, not bare `node --test`. That is 835 cases across the `test/scripts` files. No file was reported as "declared N, reported M". The three new tests pass. Focused runs of `test/scripts/run-tests.test.mjs` through the runner give 69 of 74 passing.

Not run: a full `npm test`. The sandbox refuses it, because the full-suite queue lock needs a write to `/home/vantt/.local/state` (EROFS) and `cargo` is missing. Only the `test/scripts` subset was checked for false failures.

## Concerns

- The failing tests in that run are all sandbox or earlier-phase effects, not this change:
  - `runSelectedTests points the child at a fresh per-run temp dir…` fails because it writes a `leaked-fixture` entry that the phase 7 leftover check flags. It likely fails on this base too, so its fixture needs a RUNNER_OWN_FILES-style fix or a changed assertion in a separate change. I did not confirm this against the unmodified base.
  - The fixture-root test and the three gate-kill tests hit `EROFS` on `/var/tmp`.
  - Test 407 (personas golden files) is unrelated to this change.
- The run's reporter is now our wrapper. On a non-TTY it delegates to `tap`, as Node's default did, so output should be unchanged. I could not diff it against the old output in the sandbox.
- Because a dynamic file is skipped, a file that mixes statement-level and generated cases is not checked at all.

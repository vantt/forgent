# Phase 1 report: loop test split

Status: split done and checked for equivalence; timing, load and leak criteria NOT measured here (see "Not proven").

## What changed

`test/runner/loop.test.mjs` (3757 lines, 94 cases) is split by topic. Code moved verbatim; only relative import paths
changed (one directory deeper under `test/runner/loop/`).

| file | cases | lines |
|---|---|---|
| `test/runner/loop.test.mjs` (dispatch circle, sweeps, parallelism, fan-out) | 14 | ~500 |
| `test/runner/loop/loop-verify-retry-breaker.test.mjs` | 13 | ~340 |
| `test/runner/loop/loop-startup-reap.test.mjs` (reap, CAS conflict, dry-run, binary) | 15 | ~300 |
| `test/runner/loop/loop-discovery-capture-watch.test.mjs` | 15 | ~415 |
| `test/runner/loop/loop-discovery-dispatch.test.mjs` | 9 | ~265 |
| `test/runner/loop/loop-driver-steps.test.mjs` | 9 | ~530 |
| `test/runner/loop/loop-validate-plan-happy.test.mjs` | 5 | ~210 |
| `test/runner/loop/loop-validate-plan-staleness.test.mjs` | 14 | ~770 |
| `test/runner/loop/loop-fixture.helper.mjs` (shared fixtures, exported verbatim) | - | ~335 |

Total 94 cases, none deleted, none added. Every file imports `test/helpers/process-tmp-root.mjs` first.

## Equivalence checks that ran

- Line-multiset diff of `git show HEAD:test/runner/loop.test.mjs` against the union of the new files, ignoring import
  lines: the only differences are the six `../../src` and `../../bin` path rewrites. No code line lost or added.
- All 94 `test(` titles present once; `node --check` passes on all nine files.

## Findings from the evidence

- Step 2 (temp-dir leak): `loop.test.mjs` already imports `process-tmp-root.mjs` first and every fixture dir comes from
  `makeFixtureDir` (`test/helpers/fixture-dir.mjs`), which registers an exit hook. The leak the runner reports is
  counted in `scripts/run-tests.mjs` *before* it removes the run's fixture root, and a watchdog SIGKILL skips every exit
  hook. The leak is therefore a consequence of the 600 s kill, not a fixture bug: the cure is a file that finishes (the
  split), not a different cleanup. No cleanup code was changed.
- Slow cases seen in this sandbox: two cases take about 20 s each (a holding/rendezvous worker waiting its 20 s bound),
  everything else 0.3 to 5 s. In this sandbox the unsplit file never ran past case 91 before I stopped it.

## Not proven (blocked by this environment)

This producer itself runs inside a confined worker. The loop's dispatch admission refuses a writing dispatch from
inside a confined worker (`nested-write-from-confined-worker`, reproduced by logging the first case's result: exit
code 4), so 58 of the 91 cases that reported fail in the unsplit baseline (via `scripts/run-tests.mjs`: 91 reported,
33 pass). The same run of the split files through `scripts/run-tests.mjs` was started but never got past "Blocking
waiting for file lock on build directory" (another session held cargo's build lock), so no after-split pass/fail set
exists; a direct `node --test` run of the split files is invalid (it lacks the host binary: `host-missing`).
Consequences:

- Acceptance 1 timing (every file under 300 s alone, twice, plus under `--test-concurrency=6` beside
  `cargo test --workspace`) was not measured. By case count each file holds 5 to 15 cases; unconfined, one case costs a
  few seconds, so each is expected far below 300 s, but that is an estimate, not a measurement.
- Acceptance 2 (`git-spawn-failed` at the driver-loop scout case, now in `loop-driver-steps.test.mjs`) was not
  reproduced; the case cannot reach the git call here. Static finding only: the error is raised in
  `packages/git/rust/src/driver.rs:1535` when `containment.spawn_in` fails, which is production code outside this
  footprint. No fixture change was made on a guess, and no retry or timeout was added.
- No run showed the temp-dir leak line gone; it follows from files finishing, which is unmeasured here.

## Needs a run outside confinement

`node scripts/run-tests.mjs test/runner/loop.test.mjs test/runner/loop/*.test.mjs` twice, once beside
`cargo test --workspace` at `--test-concurrency=6`; record per-file seconds and the scout case's errno.

## Land-gate host run (land ticket c-904628-1796706849984)

The land gate ran on the host, outside confinement. `test/runner/loop/loop-verify-retry-breaker.test.mjs`: 174 of 175
cases passed; total gate duration 252.6 s. The one failure was a `ReferenceError: DUMMY_CONFIG is not defined` at case
`worker-spawn-fail: an executor the operating system cannot start -> retry per matrix, then park to blocked`
(line 139) — a split defect, not a test defect: the file used `DUMMY_CONFIG` but its import from
`./loop-fixture.helper.mjs` (line 10) did not name it, while the helper already exported it.

## Split-import repair

Fixed in this unit, tests only — no test body changed, nothing skipped, retried or weakened:

- `test/runner/loop/loop-verify-retry-breaker.test.mjs`: added `DUMMY_CONFIG` to the `./loop-fixture.helper.mjs` import.
- Every other free identifier was checked by a real scan, not by eye. Command (from the repo root):
  `node /tmp/fgos-work/free-idents.mjs` — an espree parse of each file plus `eslint-scope` analysis, taking the
  `global` scope's `through` references as free identifiers, intersected with the top-level names (imports and
  top-level declarations) of `git show d2ff6f4477:test/runner/loop.test.mjs`. Result after the fix: `RESULT: no gaps`
  across `test/runner/loop.test.mjs`, all seven `test/runner/loop/*.test.mjs` and `loop-fixture.helper.mjs`; the only
  free names left are ECMAScript globals (`JSON`, `process`, `Date`, `Object`, `String`, `parseInt`, `RegExp`, ...).
  Before the fix the scan reported exactly one gap: `loop-verify-retry-breaker.test.mjs: MISSING-FROM-ORIGINAL
  DUMMY_CONFIG @ line 145`. Names inside generated worker-script string literals are not parsed as code, so they
  cannot appear in this result. A second check confirmed every name each file imports from `loop-fixture.helper.mjs`
  is actually exported by it.
- Two stale comments corrected: `test/runner/loop/loop-fixture.helper.mjs:43-44` said every worker is a script "this
  file writes" — it is the shared helper for eight files; `test/runner/loop/loop-discovery-dispatch.test.mjs:22`
  pointed at `writeDiscoveringExecutor`, which now lives in `loop-discovery-capture-watch.test.mjs`.

Re-run inside this still-confined producer: `node --check` passes on all nine files, and the `worker-spawn-fail` case
no longer fails on `DUMMY_CONFIG` — it reaches the loop and fails only on this sandbox's own
`nested-write-from-confined-worker` refusal (exit 4), the same confinement limit recorded under "Not proven" above.
The host-side pass/fail of these 175 cases is therefore still unmeasured from here.

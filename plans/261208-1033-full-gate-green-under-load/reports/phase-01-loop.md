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

## Second land-gate host run and coverage gap (c-904628 & c-914860)

Two host land-gate runs executed `test/runner/loop/loop-verify-retry-breaker.test.mjs` under load from four concurrent units on the host:

| Land ticket | Log | Cases | Pass | Fail | Gate duration | Case 104 (`verify passes but the worker changed nothing`) |
|---|---|---|---|---|---|---|
| `c-904628-1796706849984` | `/home/vantt/projects/forgent/.fgos/runtime/land/land-3709733-1796706853401250613-1.log` | 175 | 174 | 1 (`worker-spawn-fail` missing `DUMMY_CONFIG`, fixed in `1d3fe6ed82`) | 252.6 s (`252577.63 ms`) | **PASS** (`11281.36 ms`); both dispatches ended `outcome=execution-failure` |
| `c-914860-1796709106072` | `/home/vantt/projects/forgent/.fgos/runtime/land/land-2818441-1796709108496504314-1.log` | 175 | 174 | 1 (`verify passes but the worker changed nothing` at `:126`, `1 !== 0`) | 260.0 s (`259973.11 ms`) | **FAIL** (`86852.25 ms`); 1 dispatch (`outcome=execution-failure`), then `exitCode: 1` |

**Incomplete host test coverage:** In both runs, the land door executed only the **last** `--test` path (`node scripts/run-tests.mjs test/architecture.test.mjs test/setup/git-mutation-census.test.mjs test/scripts/doc-health.test.mjs test/scripts/check-decision-citation-drift.test.mjs test/scripts/mailbox-behaviour-v7n.test.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs 'test/runner/loop/loop-verify-retry-breaker.test.mjs'`), so **the other seven split files** (`test/runner/loop.test.mjs`, `loop-startup-reap.test.mjs`, `loop-discovery-capture-watch.test.mjs`, `loop-discovery-dispatch.test.mjs`, `loop-driver-steps.test.mjs`, `loop-validate-plan-happy.test.mjs`, `loop-validate-plan-staleness.test.mjs`) **have not yet been run on the host**.

## Root-cause proof: `writeNoChangeExecutor`, `outcome=execution-failure`, and the 86.9 s `exitCode: 1` failure

### 1. Why `writeNoChangeExecutor` ends `outcome=execution-failure` (not load-induced)

Even in the **passing** host run (`land-3709733`, lines 1045 and 1049), **both** dispatches of `writeNoChangeExecutor` (`unit-run-1796706973789-00fabeee` and `unit-run-1796706978378-70c7a40f`) ended `outcome=execution-failure`, and Case 104 still passed in `11.28 s`. That outcome is deterministic by construction:

1. `confinedEntry` (`test/runner/loop-worker-fixture.helper.mjs:28`) registers the fixture executor as `kind: 'agent'`, and `workUnitFor` (`src/runner/work-dispatch.mjs:497`) sets `writes: ['**']` (mutating).
2. `writeNoChangeExecutor` (`test/runner/loop/loop-fixture.helper.mjs:131-140`) runs `import fs from 'node:fs';` — zero worktree writes (`changedFiles: []`) and no `outbox/result-1.json` claim (`agentClaim: null`).
3. `derive_floor` (`packages/execution/rust/src/run_result/reader.rs:869-904`) evaluates `read_only = false`, `external = false`, `claim = null` -> `done("no-evidence", "no-evidence")` (even a `done` claim returns `no-evidence` when `external` is false at `reader.rs:894-898`), and `run_outcome` (`reader.rs:980-986`) maps `no-evidence` to `category = "infra"` (`infra_failure = true`), settling the seat as `outcome = "execution-failure"` (`packages/execution/engine/src/unit_run/run.rs:1966`).
4. `spawnWorker` (`src/runner/work-dispatch.mjs:170-172`) prints `fgos: dispatch ... outcome=execution-failure`, checks `hasUncommittedChanges(cwd)` (false, `work-dispatch.mjs:214-217`), and **returns** `{ ...facts, commit: 'none', runnerCommit: seat.commit ?? null, outcome: 'execution-failure' }` without throwing.
5. `dispatchClaimedItem` (`src/runner/loop.mjs:1035-1079`) runs `runGoalCheck` (`test -f seed.txt` -> `passed: true`) with `facts.aheadCount === 0`, classifies the round as `verify-miss`, retries once, and parks with `exitCode: 0`.

### 2. Why `land-2818441` failed at `loop-verify-retry-breaker.test.mjs:126` (`exitCode: 1`) after 86.9 s

In `land-2818441`:
- Attempt 1 created `unit-run-1796709298688-93a03aa3` (~6.1 s into the test), returned from `spawnWorker` printing `fgos: dispatch ... outcome=execution-failure` (line 1036), and ran `removeDispatchWorktree` (`src/runner/loop.mjs:1121`, printing `worktree-cwd-unreadable` warnings at lines 1037-1039).
- Attempt 2 entered `dispatchClaimedItem`'s `try` block, created a worktree (`createDispatchWorktree`), called `spawnWorker` -> `runUnitInHost`, **threw before `src/runner/work-dispatch.mjs:170` (`fgos: dispatch`)**, and ran `removeDispatchWorktree` in `finally` (lines 1040-1043, where line 1043 also observed `pid=3208571 comm="apport"`).
- `loop-verify-retry-breaker.test.mjs:125` (`assert.equal(result.outcome, 'drained')`) **passed**, while line 126 (`assert.equal(result.exitCode, 0)`) **failed** with `actual: 1` after `86852.25 ms` (`80749 ms` between `unit-run-1796709298688` and Test 105's `unit-run-1796709379437`).

By elimination over `src/runner/loop.mjs`:
- `drainOnce` returns `{ outcome: 'drained', ..., exitCode: haltExitCode ?? 0 }` (`src/runner/loop.mjs:1646`), where `haltExitCode` is set only when `r.outcome === 'halted'` (`loop.mjs:1635`).
- `claimAndDispatch`'s catch (`loop.mjs:1245-1250`) maps `EXIT_CODES[category]` (`packages/host-runtime/contracts/exit-codes.v1.json`: `{2, 3, 4, 5, 7, 8, 9}`), never `1`; an unmapped category rethrows out of `runOnce` (which would fail before line 125).
- `loop.mjs:1195` (`breaker.isTripped`) requires `BREAKER_MISSES = 3` (`src/runner/anti-loop.mjs:80`) misses recorded at `loop.mjs:1080` (post-`fgos: dispatch`), impossible with one `fgos: dispatch`.
- Therefore **`src/runner/loop.mjs:1199` (`if (decision.action === 'halt') return { ..., exitCode: 1 }`)** is the only path that can return `{ outcome: 'drained', exitCode: 1 }` after Attempt 2 ran `finally` without `fgos: dispatch`. That occurs when `loop.mjs:1084` catches an error with `typeof err?.errorClass === 'string'` whose `errorClass` is `'corrupt-log'`, `'state-conflict'`, or **absent from `RECOVERY` (`src/runner/recovery.mjs:129-147`)** (falling back to `action: 'halt'` at `recovery.mjs:165-167`).

Because `loop-verify-retry-breaker.test.mjs:121-126` captured `logs` in a local array and did not include `result` or `logs` in the line-126 assertion failure message, the exact `errorClass` returned in Attempt 2 was not printed in `land-2818441`.

### 3. Candidates checked (with exact lines)

1. **Fixture `timeoutMs: 30000` / soft deadline (`configFor` and `DUMMY_CONFIG` in `test/runner/loop/loop-fixture.helper.mjs:247,257`, and `src/runner` timeout handling):**
   - `apps/fgos/src/wiring/unit_run_host/host.rs:449` and `packages/execution/engine/src/assignment_runner/execute.rs:581-584` forward `timeoutMs: 30000` to `build_envelope` (`packages/run-supervisor/rust/src/controller/launch.rs:488`), setting `softAt = now + timeout_ms + lane_wait_ms`.
   - When `softAt` fires, `packages/execution/rust/src/run_result/writer.rs:55,67,92` sets `failure.code = "execution-timeout"`, `src/runner/work-dispatch.mjs:203-205` throws `DispatchError('worker-timeout')`, and `src/runner/recovery.mjs:131` retries once and **parks with `exitCode: 0`** (`loop.mjs:1203`) — it cannot produce `exitCode: 1`. Likewise, `runGoalCheck` (`src/runner/goal-check.mjs:80-84`) timing out at `config.timeoutMs` sets `errorClass: 'verify-timeout'` (`loop.mjs:1072-1073`), which `recovery.mjs:133` also parks with `exitCode: 0`.
   - Load-spike measurements from the two host logs: Test 103 in `land-2818441` took `56.11 s` across 2 dispatches; Test 104 took `86.85 s`; Test 113 in `land-3709733` took `99.82 s` across 2 dispatches (`73.7 s` from Attempt 2's `unitRunCreated` to test completion) and still passed without `worker-timeout` (`softAt` only bounds the supervised agent, while lock/checkout/close waits sit outside it). `timeoutMs` is a round budget measuring wall-clock speed, not a stand-in for an event, so per phase instructions it is left unchanged at `30000`.
2. **Executor script startup (`writeNoChangeExecutor`):** Covered in §1 above (`test/runner/loop/loop-fixture.helper.mjs:131-140`, `test/runner/loop-worker-fixture.helper.mjs:28`, `packages/execution/rust/src/run_result/reader.rs:869-904`). Leaving the worktree untouched is the contract under test; changing it to write files would destroy the `verify-miss` test.
3. **Shared resources between cases (lane seats, locks, counter file):**
   - `counterFile` (`loop-fixture.helper.mjs:273-281,314-324`): `setup()` creates a fresh `repoRoot`, `scriptDir`, and `worktreeDir` per test case, and `countRuns` counts `<repoRoot>/.fgos/assignments/unit-run-*/` inside that test's own repo (`loop-worker-fixture.helper.mjs:94-114`). Not shared.
   - `dispatch-cwd` lock (`packages/run-supervisor/rust/src/controller/cwd_lock.rs:27`): lives under `<repoRoot>/.fgos/locks/`, per test case. Not shared.
   - Lane seats (`core/config-standard/workerSlots.yaml:4-8`: `ceiling: 4, laneWaitSec: 900`, `packages/holder-lock/rust/src/state_root.rs:104-119`): `scripts/run-tests.mjs:303-336` (`buildTestEnv`) strips `FGOS_STATE_ROOT`, `FGOS_STATE_HOME`, and `XDG_STATE_HOME`, and `test/runner/confinement-registry-fixture.helper.mjs:21-27` (loaded by `loop-fixture.helper.mjs:27`) assigns a file-local `XDG_STATE_HOME`, so lane locks are isolated per test file when invoked via `run-tests.mjs`. (`test/helpers/config-fixture.mjs:79-127` assigns a per-process `HOME` and cases in the file run sequentially.)

### 4. Changes made and production `needsWrites`

- **Test-only diagnostic change in `test/runner/loop/loop-verify-retry-breaker.test.mjs:24,126`:** included `JSON.stringify({ dispatched: result.dispatched, logs })` in the `result.exitCode === 0` assertion failure message (matching the existing `JSON.stringify(logs)` pattern at lines 25 and 127) so any future `halted` failure exposes the exact `errorClass` and runner log instead of hiding it. No assertion condition, retry, skip, or timeout was weakened or altered.
- **Production files needing investigation (`needsWrites`, not edited here):**
  - `src/runner/recovery.mjs:129-175` and `src/runner/loop.mjs:1084-1200` — `resolveAction` falls back to `action: 'halt'` (`exitCode: 1`) for any `RunUnitError` / `DispatchError` infrastructure `errorClass` not in `RECOVERY` (such as `lock-driver-unavailable`, `lock-registry-invalid`, `lock-order-violation`, `lock-handle-invalid`, `attempt-in-flight`, `capacity-held`, `launch-write-failed`, `envelope-not-canonical`, `launch-collision`, `run-cancelled`, `assignment-dir-not-created`).
  - `src/runner/work-dispatch.mjs:170-217` — `spawnWorker` prints `outcome=execution-failure` before throwing `worker-timeout` / `worker-spawn-fail` / `worker-failed`, and relies on `hasUncommittedChanges` when `no-evidence` yields `execution-failure`.

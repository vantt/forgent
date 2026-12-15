# `test/rust-host/closing-block.test.mjs` — Ten Sequential Runs (2026-12-15)

Worktree: `/home/vantt/projects/forgent-worktrees/261213-0816-narrow-test-evidence-p08`
Command (executed strictly sequentially, one after another, never in parallel):

```sh
node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs
```

Code changes made: **none** (only this report was written).

## Summary

- **10 / 10 runs exited `1`**, with **0 passed** and **7 failed** tests in every run.
- Run 1 built the Rust workspace (`113.776s` wall); Runs 2–10 ran in `36.495s–36.922s` wall (of which the Node test TAP `duration_ms` was ~`30.6s–31.1s`).
- **Sandbox-caused:** **Yes** — not a product test failure. Every failure occurred in the shared `before` hook of `useInitializedWorkspace` (`test/rust-host/fgctl-init-fixture.mjs:286`) when `fgctl init` refused with `git-predecessor-writer-live` because the worker runs inside an `fgos-confinement` Linux PID namespace (`!fgos_process::facts::pid_ns().is_initial`) that hides host processes.

## Run-by-Run Results

| Run | Exit code | Wall seconds | TAP duration_ms | Passed (0) | Failed (7) | Code / Name | Sandbox-caused |
|---:|---:|---:|---:|---|---|---|---|
| 1 | 1 | 113.776 | 31135.600 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 2 | 1 | 36.906 | 30792.067 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 3 | 1 | 36.761 | 30761.375 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 4 | 1 | 36.657 | 30639.879 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 5 | 1 | 36.922 | 30820.951 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 6 | 1 | 36.495 | 30583.488 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 7 | 1 | 36.638 | 30722.334 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 8 | 1 | 36.704 | 30687.780 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 9 | 1 | 36.686 | 30747.416 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |
| 10 | 1 | 36.730 | 30733.135 | `(none)` | All 7 tests (T1–T7, `hookFailed`) | `ERR_ASSERTION` / `AssertionError` | Yes (PID namespace hides host processes) |

### Test Names in `test/rust-host/closing-block.test.mjs`

Passed in Runs 1–10: *(none)*

Failed in Runs 1–10 (identical 7 tests in every run):

1. **T1:** `init ends on Ready and one runnable next step, exits 0 and completes the transaction when doctor is ok; a clean doctor ends the tail after init and one doctor run, and a rerun of the active release says nothing to do` (`test/rust-host/closing-block.test.mjs:153:1`)
2. **T2:** `a doctor that still names a fix runs doctor --fix (its fixes, then its rows) and a second doctor before the closing block` (`test/rust-host/closing-block.test.mjs:185:1`)
3. **T3:** `init lists each failing check with its fix, exits 2 (precondition) and marks the transaction degraded when doctor is not ok` (`test/rust-host/closing-block.test.mjs:199:1`)
4. **T4:** `verify prints one line naming the short digest of the verified release` (`test/rust-host/closing-block.test.mjs:224:1`)
5. **T5:** `status ends with one line naming the active release, or the command to run when there is none` (`test/rust-host/closing-block.test.mjs:231:1`)
6. **T6:** `repair keeps the release tag the committed pin already names` (`test/rust-host/closing-block.test.mjs:241:1`)
7. **T7:** `an upgrade to the release that is already active names the active release digest in its up-to-date line` (`test/rust-host/closing-block.test.mjs:251:1`)

## Full Failure Texts

### 1. Test Runner Error (identical across all 7 tests in Runs 1–10)

All 10 runs exited with status `1` and emitted the exact same failure payload for every test (`not ok 1` through `not ok 7`):

- **Process exit code:** `1`
- **Failure type:** `hookFailed`
- **Error `code`:** `ERR_ASSERTION`
- **Error `name`:** `AssertionError`
- **Expected / Actual / Operator:** `0` / `1` / `strictEqual`

```text
  failureType: 'hookFailed'
  error: |-
    fgctl init of the shared workspace must succeed: Error: git-predecessor-writer-live: process scan unavailable or incomplete: the scan runs inside a PID namespace that hides the host's processes; run it from the host
    
    
    1 !== 0
    
  code: 'ERR_ASSERTION'
  name: 'AssertionError'
  expected: 0
  actual: 1
  operator: 'strictEqual'
  stack: |-
    TestContext.<anonymous> (file:///home/vantt/projects/forgent-worktrees/261213-0816-narrow-test-evidence-p08/test/rust-host/fgctl-init-fixture.mjs:286:12)
    TestHook.runInAsyncScope (node:async_hooks:227:14)
    TestHook.run (node:internal/test_runner/test:1402:25)
    TestHook.run (node:internal/test_runner/test:1757:18)
    TestHook.run (node:internal/util:581:20)
    Test.createHook (node:internal/test_runner/test:1117:33)
    node:internal/test_runner/harness:426:12
    useInitializedWorkspace (file:///home/vantt/projects/forgent-worktrees/261213-0816-narrow-test-evidence-p08/test/rust-host/fgctl-init-fixture.mjs:272:3)
    file:///home/vantt/projects/forgent-worktrees/261213-0816-narrow-test-evidence-p08/test/rust-host/closing-block.test.mjs:215:16
    ModuleJob.run (node:internal/modules/esm/module_job:561:25)
```

### 2. Process `stderr` Across Runs 1–10

The `fgctl init` child `stderr` captured by `runFgctl` inside the failing assertion was:

```text
Error: git-predecessor-writer-live: process scan unavailable or incomplete: the scan runs inside a PID namespace that hides the host's processes; run it from the host
```

The outer command `node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs` emitted Cargo build output and the `run-tests` concurrency diagnostic on process `stderr`:

- **Run 1 `stderr` (319 lines, 16,748 bytes):** Initial Cargo compilation of dependencies and workspace crates (`Compiling fgos-node-addon`, `fgos`, etc. for `release` in `1m 20s` and `dev` in `0.26s` / `0.18s`, plus 3 `arraydeque` `mismatched_lifetime_syntaxes` warnings repeated across builds), ending with:
  ```text
  run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 25600 MiB (no cap, available 25600 MiB), 24 cores
  ```
- **Runs 2–10 `stderr` (137 lines, 6,642 bytes each):** Identical across Runs 2–10 modulo the `release` `Finished` duration (`4.93s` in Run 2) and the available MiB reported on the `run-tests` line:
  - Run 2: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 26005 MiB (no cap, available 26005 MiB), 24 cores`
  - Run 3: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 25995 MiB (no cap, available 25995 MiB), 24 cores`
  - Run 4: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 25761 MiB (no cap, available 25761 MiB), 24 cores`
  - Run 5: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 25931 MiB (no cap, available 25931 MiB), 24 cores`
  - Run 6: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 26566 MiB (no cap, available 26566 MiB), 24 cores`
  - Run 7: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 25963 MiB (no cap, available 25963 MiB), 24 cores`
  - Run 8: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 26174 MiB (no cap, available 26174 MiB), 24 cores`
  - Run 9: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 25890 MiB (no cap, available 25890 MiB), 24 cores`
  - Run 10: `run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 26125 MiB (no cap, available 26125 MiB), 24 cores`

Full `stderr` text from Run 2 (representative of Runs 2–10):

```text
warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1291:17
     |
1291 |     pub fn iter(&self) -> Iter<T> {
     |                 ^^^^^     ^^^^^^^ the same lifetime is hidden here
     |                 |
     |                 the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
     = note: `#[warn(mismatched_lifetime_syntaxes)]` on by default
help: use `'_` for type paths
     |
1291 |     pub fn iter(&self) -> Iter<'_, T> {
     |                                +++

warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1317:21
     |
1317 |     pub fn iter_mut(&mut self) -> IterMut<T> {
     |                     ^^^^^^^^^     ^^^^^^^^^^ the same lifetime is hidden here
     |                     |
     |                     the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
help: use `'_` for type paths
     |
1317 |     pub fn iter_mut(&mut self) -> IterMut<'_, T> {
     |                                           +++

warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1497:21
     |
1497 |     pub fn drain<R>(&mut self, range: R) -> Drain<T, CAP, B>
     |                     ^^^^^^^^^               ^^^^^^^^^^^^^^^^ the same lifetime is hidden here
     |                     |
     |                     the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
help: use `'_` for type paths
     |
1497 |     pub fn drain<R>(&mut self, range: R) -> Drain<'_, T, CAP, B>
     |                                                   +++

warning: `arraydeque` (lib) generated 3 warnings (run `cargo fix --lib -p arraydeque` to apply 3 suggestions)
   Compiling fgos-node-addon v0.2.0 (/home/vantt/projects/forgent-worktrees/261213-0816-narrow-test-evidence-p08/packages/execution/node-addon)
    Finished `release` profile [optimized] target(s) in 4.93s
warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1291:17
     |
1291 |     pub fn iter(&self) -> Iter<T> {
     |                 ^^^^^     ^^^^^^^ the same lifetime is hidden here
     |                 |
     |                 the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
     = note: `#[warn(mismatched_lifetime_syntaxes)]` on by default
help: use `'_` for type paths
     |
1291 |     pub fn iter(&self) -> Iter<'_, T> {
     |                                +++

warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1317:21
     |
1317 |     pub fn iter_mut(&mut self) -> IterMut<T> {
     |                     ^^^^^^^^^     ^^^^^^^^^^ the same lifetime is hidden here
     |                     |
     |                     the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
help: use `'_` for type paths
     |
1317 |     pub fn iter_mut(&mut self) -> IterMut<'_, T> {
     |                                           +++

warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1497:21
     |
1497 |     pub fn drain<R>(&mut self, range: R) -> Drain<T, CAP, B>
     |                     ^^^^^^^^^               ^^^^^^^^^^^^^^^^ the same lifetime is hidden here
     |                     |
     |                     the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
help: use `'_` for type paths
     |
1497 |     pub fn drain<R>(&mut self, range: R) -> Drain<'_, T, CAP, B>
     |                                                   +++

warning: `arraydeque` (lib) generated 3 warnings (run `cargo fix --lib -p arraydeque` to apply 3 suggestions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.05s
warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1291:17
     |
1291 |     pub fn iter(&self) -> Iter<T> {
     |                 ^^^^^     ^^^^^^^ the same lifetime is hidden here
     |                 |
     |                 the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
     = note: `#[warn(mismatched_lifetime_syntaxes)]` on by default
help: use `'_` for type paths
     |
1291 |     pub fn iter(&self) -> Iter<'_, T> {
     |                                +++

warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1317:21
     |
1317 |     pub fn iter_mut(&mut self) -> IterMut<T> {
     |                     ^^^^^^^^^     ^^^^^^^^^^ the same lifetime is hidden here
     |                     |
     |                     the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
help: use `'_` for type paths
     |
1317 |     pub fn iter_mut(&mut self) -> IterMut<'_, T> {
     |                                           +++

warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1497:21
     |
1497 |     pub fn drain<R>(&mut self, range: R) -> Drain<T, CAP, B>
     |                     ^^^^^^^^^               ^^^^^^^^^^^^^^^^ the same lifetime is hidden here
     |                     |
     |                     the lifetime is elided here
     |
     = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
help: use `'_` for type paths
     |
1497 |     pub fn drain<R>(&mut self, range: R) -> Drain<'_, T, CAP, B>
     |                                                   +++

warning: `arraydeque` (lib) generated 3 warnings (run `cargo fix --lib -p arraydeque` to apply 3 suggestions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
run-tests: test concurrency 23 from memory: per-slot peak 617 MiB (14188 MiB at concurrency 23), budget 26005 MiB (no cap, available 26005 MiB), 24 cores
```

## Sandbox Causation Analysis

**Caused by the sandbox (`Yes` — PID namespace / denied host process visibility), not a product test failure:**

1. `test/rust-host/closing-block.test.mjs:215` calls `useInitializedWorkspace(...)` at module load, which registers a `before()` hook on the root test context (`test/rust-host/fgctl-init-fixture.mjs:272`). When that hook fails at `fgctl-init-fixture.mjs:286`, Node's test runner marks every test in the file (`not ok 1`..`7`) with `failureType: 'hookFailed'`.
2. Inside `fgctl init`, the Git WAL activation gate runs the host's process quiesce scan (`packages/distribution/rust/src/git_gate.rs:186-203`).
3. `packages/holder-lock/rust/src/route.rs:1011-1018` explicitly detects when the scan is running inside a non-initial Linux PID namespace (`!fgos_process::facts::pid_ns().is_initial`) and emits `result: "unavailable"` (`EXIT_UNAVAILABLE`) with detail `"the scan runs inside a PID namespace that hides the host's processes; run it from the host"`.
4. `validate_predecessor_scan` (`packages/distribution/rust/src/git_gate.rs:191-203`) rejects `result == "unavailable"` as `git-predecessor-writer-live: process scan unavailable or incomplete: ...`, so `fgctl init` exits `1`.

Because this session runs inside `fgos-confinement` (a Linux PID namespace where host processes are invisible), the failure is deterministic across all 10 runs and reflects the sandbox environment rather than a regression in `closing-block.test.mjs` or `fgctl`.

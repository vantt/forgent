# Phase 14 report: tests leave no temp fixture trees behind

## Changes
- One drop guard per crate, one door each:
  - fgos-git: `invocation_root.rs` `test_support::scratch()` returns the `ScratchGuard` itself (removed on drop, passed
    or failed). The `Tree` Drop, the old `scratch_guard`, and the driver tests' own `Temp` copy are gone; `driver.rs`
    tests use a small `temp()` that calls `scratch()` and sets mode 0700. `store_admission.rs` uses `scratch()`.
  - fgos-execution-engine: `tests/common/mod.rs` holds the `Scratch` guard and `scratch(prefix, label)` (unique per
    call, real path). `settlement.rs`, `transport.rs`, `assignment_runner.rs`, `confinement_driver.rs` and
    `confinement_cleanup.rs` use it, so the formerly unguarded `scratch()` helpers now remove their trees.
  - Other guards from before: `gateway_control.rs` (`Scratch`), `portfolio_check.rs` (`TempDir`), identity `signing.rs` /
    `shared.rs` (`Root`). `distribution/test_scratch.rs` already had one.
  - `apps/fgos/tests/cli_tests.rs`: `DevManifest` (guarded; `InitWorld` holds one manifest). Its directory name now
    carries an atomic counter, so two tests never share a directory and delete it under each other.
- `scripts/run-tests.mjs`: `withRunRoot` makes ONE `fgos-test-run-*` root (same name and owner marker as the suite's
  run dir, so `sweepDeadRunTemps` also sweeps a root a killed run left) before any staging or build, points TMPDIR /
  TMP / TEMP at it for every cargo build (`ensureGitAddon`, `ensureHostBin`, `ensureReleaseArtifacts`) and every
  child, and removes it when the run ends, fails or the process exits. A TMPDIR that does not exist falls back to
  `os.tmpdir()`. The CLI entry wraps the chosen-files run and the full run in it; `ensureReleaseArtifacts` no longer
  makes a root of its own. `test/scripts/run-tests.test.mjs` has one case proving the build and the child share
  one root, the root and the compiler file in it are gone after a failing child, the caller env is restored, and a
  missing TMPDIR falls back.

## Verification (`--target-dir /tmp/fgos-work/target-p14`, `-j 4`)
- `cargo test -p fgos-git`: all pass.
- Engine `settlement` 36, `transport` 27, `confinement_driver` 29: pass.
- Engine `assignment_runner` (5 fail of 29) and `confinement_cleanup` (3 fail of 14): the same failures occur with the
  original files restored, so they are not from this change (assignment_runner: its stub supervisor exits 1 before
  binding; confinement_cleanup: the dead-owner sweep vectors).
- `cargo check -p fgos --tests`: compiles. `cli_tests` not re-run here (its `RunWorld` tests need a writable nested
  cargo target; see earlier note).
- `node --test --test-name-pattern="one per-run root" test/scripts/run-tests.test.mjs`: passes.

## Not done
- `/tmp/r` before/after counts: taken by the lead later, not measured here.

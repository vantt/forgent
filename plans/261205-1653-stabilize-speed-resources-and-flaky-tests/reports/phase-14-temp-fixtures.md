# Phase 14 report: tests leave no temp fixture trees behind

## Changes
- Guards that remove their tree on drop (passed or failed): `invocation_root.rs` (`scratch_guard`, used by the
  in-file tests), `gateway_control.rs` tests (`Scratch`), `cli_tests.rs` (`DevManifest`; `InitWorld` holds one
  manifest instead of writing one per command), `portfolio_check.rs` (`TempDir`), identity `signing.rs` / `shared.rs`
  (`Root`), engine `settlement.rs` / `transport.rs` (`Scratch`; fixtures that return a path derived from a scratch
  tree return a holder so the tree outlives the caller's use), and `store_admission.rs` tests (`World` now holds
  `scratch_guard` instead of its own `Drop`). `distribution/test_scratch.rs` already had a drop guard; no change needed.
- `scripts/run-tests.mjs`: `ensureReleaseArtifacts` builds under its own `TMPDIR` root (so `cc*.o` files go with it),
  removed in `finally`. The suite run already had a per-run root. `test/scripts/run-tests.test.mjs` proves the build
  root is removed when the build fails.

## Verification (`--target-dir /tmp/fgos-work/target-p14`, `-j 4`)
- `cargo test -p fgos-execution-engine --test settlement --test transport`: 36 and 27 pass.
- `cargo test -p fgos-git`, `-p fgos-identity`, `-p fgos-distribution`: pass.
- `cargo test -p fgos --test portfolio_check`: 21 pass.
- `cargo test -p fgos --test cli_tests`: 110 pass, 8 fail. All 8 are `RunWorld` tests whose nested `cargo build` of
  fgos-node-addon opens the read-only `/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target`
  (`--target-dir` is not inherited and the env var could not be set here). Not related to the guards.
- `node --test test/scripts/run-tests.test.mjs`: the new test passes. 6 other tests fail with sandbox causes
  (`EROFS` on `/var/tmp/fgos-test-fixtures-XXXXXX`, missing temp base). They exercise `runSelectedTests`, which this
  change does not touch. Not confirmed on a clean tree.

## Not done
- `/tmp/r` before/after counts: not measured. The sandbox blocks listing `/tmp`, and a full `npm test` /
  `cargo test --workspace` was beyond the focused run. Needs a run on the host.
- The engine's `settlement.rs` and `transport.rs` each carry their own small `Scratch` guard: `invocation_root.rs`'s
  guard is `cfg(test)` `pub(crate)` in fgos-git, so another crate's tests cannot reach it, and a shared engine
  `tests/common` module was outside the write scope. Merging the two engine copies (and the older unguarded
  `scratch()` helpers in `assignment_runner.rs`, `confinement_driver.rs`, `confinement_cleanup.rs`) needs a widening.
- Not run: the rest of `cargo test -p fgos-execution-engine`; only the `settlement` and `transport` binaries.

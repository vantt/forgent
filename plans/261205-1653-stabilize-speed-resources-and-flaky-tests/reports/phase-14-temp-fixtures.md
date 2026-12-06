# Phase 14 report: tests leave no temp fixture trees behind

## Changes
- Guards that remove their tree on drop (passed or failed): `invocation_root.rs` (`scratch_guard`, used by the
  in-file tests), `gateway_control.rs` tests (`Scratch`), `cli_tests.rs` (`DevManifest`; `InitWorld` holds one
  manifest instead of writing one per command), `portfolio_check.rs` (`TempDir`), identity `signing.rs` / `shared.rs`
  (`Root`). `distribution/test_scratch.rs` already had a drop guard; no change needed.
- `scripts/run-tests.mjs`: `ensureReleaseArtifacts` builds under its own `TMPDIR` root (so `cc*.o` files go with it),
  removed in `finally`. The suite run already had a per-run root. `test/scripts/run-tests.test.mjs` proves the build
  root is removed when the build fails.

## Verification (`--target-dir /tmp/fgos-work/target-p14`, `-j 4`)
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
- Remaining leak groups: `fgos-settlement-settle-*` and `fgos-transport-run-*` come from `scratch()` helpers in
  `packages/execution/engine/tests/settlement.rs:41` and `transport.rs`, outside the write scope. They need a widening.
  `packages/git/rust/src/store_admission.rs:158` still uses the unguarded `scratch` (outside scope).

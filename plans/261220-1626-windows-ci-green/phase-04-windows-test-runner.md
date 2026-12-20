# Phase 4: The test runner finishes on Windows

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md` criterion 2; `reports/measurement.md` group "Runner does not finish".
- `scripts/run-tests.mjs`, `scripts/lib/test-file-watchdog.mjs`, `scripts/lib/test-dep-recorder.mjs`, `scripts/lib/test-file-cpu.mjs`, `scripts/lib/test-file-watchdog.mjs`, `scripts/lib/test-git-config-guard.mjs`, `scripts/lib/test-shards.mjs`, `scripts/lib/host-bin.mjs`,
  `scripts/lib/git-addon-stage.mjs`, `test/scripts/run-tests.test.mjs`, `test/helpers/**` (including `process-tmp-root.mjs`).

## Files it may write

`scripts/run-tests.mjs`, `scripts/lib/test-dep-recorder.mjs`, `scripts/lib/test-file-cpu.mjs`, `scripts/lib/test-file-watchdog.mjs`, `scripts/lib/test-git-config-guard.mjs`, `scripts/lib/test-shards.mjs`, `scripts/lib/host-bin.mjs`, `scripts/lib/dev-host-manifest.mjs`,
`scripts/lib/git-addon-stage.mjs`, `test/scripts/run-tests.test.mjs`, `test/helpers/**`, and
`plans/261220-1626-windows-ci-green/reports/**`.

## Steps

1. Reproduce shard 1: `run-tests.test.mjs` runs inner runners whose `cargo build -p fgos` fails with `could not determine
   cache directory` because the sanitized environment the inner runner builds drops the variables Windows needs
   (`USERPROFILE`, `HOMEDRIVE`, `HOMEPATH`, `APPDATA`, `LOCALAPPDATA`, `SystemRoot`, `TEMP`). Fix the environment
   construction once for every platform, in `run-tests.mjs` or its lib.
2. Find the hang after that failure (an inner runner that waits for a child that never ends, a process-tree kill that
   Windows does not do with a signal) and fix it where it is. The per-file watchdog must really stop a hung file on
   Windows (job object or `taskkill /T`) and the run must report it by name.
3. Fix the temp-directory leftovers the runner reports after a killed file on Windows (open handles, a directory the
   stray's process still holds).
4. Run shard 1 and the whole of `test/scripts/run-tests.test.mjs` on a Windows scratch run until the shard ends by itself
   with its own verdict, with the default per-file timeout.

## Validation

Windows scratch run: shard 1 of 6 finishes with the default per-file timeout, `run-tests.test.mjs` green, no leftover
temp directory. Linux and macOS: same file green.

## Risk and rollback

The runner is how every other phase proves itself; a regression is loud. One revert per commit.

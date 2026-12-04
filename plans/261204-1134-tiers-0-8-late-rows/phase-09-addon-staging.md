# Phase 9: The staged addon is never rebuilt under a running suite

Capability: `code:implement`. Wave 1. Rows: `p-lw2ozhscp5` (seen again 2026-12-04,
`plans/reports/supervisor-261204-1021-wake-drain-release-rerun.md`), `p-3rynn6ad5a` (its cause is fixed in
`c698fe1f8b`; what is left is the stderr capture), `p-t2dhvgxby5` (moved here from the tier-9 plan so one plan writes this
file).

## Inputs

- `plan.md` Outcome 9, criterion 9.
- `scripts/lib/git-addon-stage.mjs`: `gitAddonDirectory` near 33-35 (keyed by checkout only), `ensureGitAddon` near 85-130
  (rebuilds in place by rename), `ensureAddonForScript` near 187 (`captureStderr: true`, prints no build line),
  `ensureHostBin` near 240-244 (`stdio: 'inherit'`, so a failure carries `stderr: null`), `cargoBuildAddon`'s
  `captureStderr`.
- `scripts/run-tests.mjs` near 865 (stages once at start; read only); `test/distribution/native-addon.test.mjs`.

## Files it may write

`scripts/lib/git-addon-stage.mjs`, `test/distribution/native-addon.test.mjs`, its report.

## Steps

1. Build a new addon into a directory keyed by its digest, and keep the old one while a process uses it, so a suite that
   fingerprinted an addon at start keeps reading it; prune unused old directories at the next stage.
2. `ensureHostBin` captures the build's stderr and puts it in the error, as `cargoBuildAddon` does.
3. `ensureAddonForScript` prints one stderr line before it builds and stays silent on reuse.
4. Tests for each in `native-addon.test.mjs`.

## Verify

`node --test test/distribution/native-addon.test.mjs`. Pass condition: criterion 9.

## Rollback

Revert the phase's merge commit; the next stage rebuilds in the old directory.

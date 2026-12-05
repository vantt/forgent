# Phase 3: why the model seed did not apply, and the fix

Status: implemented, NOT verified (the verify runs are pending for the lead).

## Why the seed did not apply in c-3339321-1796363144457

Release c-3339321-1796363144457 ran main 1b36b4bb34. There, case 3 of
`test/rust-host/fgctl-init-download-sources.test.mjs` was "download: with no pin and nothing explicit, init resolves
and installs the latest release" (`git show 1b36b4bb34:test/rust-host/fgctl-init-download-sources.test.mjs`, lines
70-110). It started fgctl with `spawn(FGCTL_BIN, ['init'], ...)` directly, never through `runFgctlRaw`, so
`seedModels` never ran for it. The release log
(`.fgos/runtime/head-tickets/supervisor-forgent/c-3339321-1796363144457.log`, line 9522) shows the left curl writing
into `.../fgctl-dl-latest-*/state/models/Xenova--multilingual-e5-small@761b726...`. Cases 1 and 2 had passed (lines
5054-5055), because they go through the seeded path.

The model root follows `FGOS_STATE_HOME` (`packages/distribution/rust/src/store.rs:74`), so a fresh state home has no
models; the machine copy matches the pkm E5_SMALL file set, so a seed would have made the fix a no-op. That case was
retired by ee11712a0b. The remaining cases all go through `runFgctl`, so they are seeded; the config pin now also
guards a run that skips the seed.

(An earlier version of this section guessed that the account home had no machine copy; the log disproves that.)

## Change

`test/rust-host/fgctl-init-fixture.mjs` only.

- `modelSource()` names the model's own subdirectory under the machine copy (found by reading the directory, no
  hardcoded revision), because a folder source is read as `<folder>/<file.path>`.
- Every `runFgctlRaw` writes `<HOME>/.fgos/config.yaml` (0600) with `docLocate.modelSource` set to a local folder,
  unless that HOME already has a global config: the machine copy's model folder when it exists, else an empty folder
  in the test process's private temp root, so with no local copy the fix reports the model missing instead of
  fetching.
- The seed stays (it makes the fix a no-op when the machine copy is complete).
- `FGCTL_TEST_MODEL_SOURCE=<value>` overrides the source for a run and disables the seed.
- Cleanup is unchanged: the temp folder sits in the `fgos-tp-*` root that `process-tmp-root.mjs` removes.

## Verify runs (pending for the lead)

1. Normal run: `node --test test/rust-host/fgctl-init-download-sources.test.mjs` — result, seconds: pending
2. `FGCTL_TEST_MODEL_SOURCE=https://127.0.0.1:1 node --test test/rust-host/fgctl-init-download-sources.test.mjs`
   — expect pass; result, seconds: pending
3. After each, `ls "${TMPDIR:-/tmp}" | grep fgos-tp-` must be empty.

Risk to check on run 1: the new global config in each run's HOME could change an assertion that lists or compares
a HOME tree (the shared workspace saves `home`), or make doctor flag the file; if so, scope the write to the cases
that need it.

## Remaining direct spawn (outside this phase's footprint)

`test/rust-host/fgctl-init.test.mjs:328` spawns fgctl directly (24 concurrent inits, no config pin). It is seeded
only because an earlier `runFgctl(['stage'])` reused its state home.

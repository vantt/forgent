# Phase 3: why the model seed did not apply, and the fix

Status: implemented, NOT verified (the verify runs were not possible in the producer sandbox; the lead runs them).

## Why the seed did not apply in c-3339321-1796363144457

Log evidence: not obtained. The sandbox denied reading
`/home/vantt/projects/forgent/.fgos/runtime/head-tickets/supervisor-forgent/c-3339321-1796363144457.log` and
`~/.local/state/fgos/models` (outside the allowed directories). What the code shows:

- `seedModels` (`test/rust-host/fgctl-init-fixture.mjs`) returns silently when `MACHINE_MODELS`
  (`os.userInfo().homedir/.local/state/fgos/models`) does not exist, and when `<stateHome>/models` already exists.
- The fix reads the model folder from `fgos_distribution::store::machine_model_root()`
  (`resolve_machine_release_store_root()/models`, which follows `FGOS_STATE_HOME`), and the source from
  `docLocate.modelSource` (`apps/fgos/src/wiring/doctor/documentation.rs:105-125`), default `huggingface`.
- Most likely cause (hypothesis, to confirm against the log): the release ticket's account home had no verified
  model copy (a fresh or confined account), so the seed was skipped without a message and the default source
  fetched with `curl`. A second possible cause is a partial copy: the seed links whatever is there, the fix then
  refetches the missing or corrupt files from the network.
- Either way the seed was a best-effort that failed open to the network. The test never named a source.

Lead: grep the log for `huggingface`, `curl`, `fetching` and `models` to confirm which of the two.

## Change

`test/rust-host/fgctl-init-fixture.mjs` only (`fgctl-init-download-sources.test.mjs` needs no edit: it runs through
`runFgctl`).

- Every `runFgctlRaw` writes `<HOME>/.fgos/config.yaml` (0600) with `docLocate.modelSource` set to a local folder,
  unless that HOME already has a global config: the machine copy when it exists, else an empty folder in the test
  process's private temp root, so with no local copy the fix reports the model missing instead of fetching.
- The seed stays (it makes the fix a no-op when the machine copy is complete).
- `FGCTL_TEST_MODEL_SOURCE=<value>` overrides the source for a run and disables the seed; it only picks a source,
  and exists for the unreachable-remote verify run.
- Cleanup is unchanged: the temp folder sits in the `fgos-tp-*` root that `process-tmp-root.mjs` removes.

## Verify runs (lead to fill in)

1. `node --test test/rust-host/fgctl-init-download-sources.test.mjs` — result, seconds: ___
2. `FGCTL_TEST_MODEL_SOURCE=https://127.0.0.1:1 node --test test/rust-host/fgctl-init-download-sources.test.mjs`
   — expect pass; the fix fails fast with connection refused and the activated/notReady path tolerates it.
   Result, seconds: ___
3. After each, `ls "${TMPDIR:-/tmp}" | grep fgos-tp-` must be empty.

Risk to check on run 1: the new global config in each run's HOME could change an assertion that lists or compares
a HOME tree (the shared workspace saves `home`), or make doctor flag the file; if so, scope the write to the cases
that need it.

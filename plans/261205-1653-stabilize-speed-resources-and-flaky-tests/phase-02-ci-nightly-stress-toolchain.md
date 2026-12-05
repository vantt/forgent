# Phase 2: CI reaches the mutation step, repeats the suite, installs its toolchain

Capability: `code:implement`. Rows: `p-qkrdwo5xj6`, `p-6ewcirmom5`, `p-xzc4voe4zh`.

## Facts

- p-qkrdwo5xj6: the six newest `selector-nightly.yml` runs (2026-11-28 to 12-04) fail at "Build Rust release binaries
  for npm tests", before the mutation step: the job cannot fetch the private `pkm-core` dependency (since `506994da28`),
  because the workflow lacks the `./.github/actions/pkm-build-env` step every cargo job of `ci.yml` has (e.g.
  `ci.yml:89-91`). The original 2026-11-11 `git worktree add` failure in `createVerifyCheckout`
  (`scripts/test-select-mutate.mjs:61`) is hidden behind it.
- p-6ewcirmom5: no workflow repeats the suite to catch intermittent races.
- p-xzc4voe4zh: on a release CI run the toolchain step is skipped (`ci.yml:81-85`, `if: ${{ !inputs.release-gate }}`),
  and `test/scripts/release-packaging.test.mjs:128-135` pins that skip. `test/runner/loop.test.mjs` now runs about 250 s
  (was 490 s) of its 600 s limit.

## Files

`.github/workflows/selector-nightly.yml`, `.github/workflows/stress.yml` (new), `.github/workflows/ci.yml`,
`test/scripts/release-packaging.test.mjs`.

## Steps

1. Add the `pkm-build-env` step (with the existing `PKM_READ_TOKEN` secret) before the cargo step of
   `selector-nightly.yml`. Dispatch one run (`gh workflow run selector-nightly.yml`); if the mutation step then fails on
   the worktree error, fix its cause in the same phase (widen for `scripts/test-select-mutate.mjs`).
2. `stress.yml`: `schedule` (weekly) and `workflow_dispatch`, never a required check; it runs the existing test shards
   three times with `pkm-build-env` and merges per-test failure counts with `scripts/merge-test-shards.mjs`.
3. In `ci.yml`, a release run installs the pinned toolchain explicitly and skips only the cache step; update the pin in
   `release-packaging.test.mjs`.
4. Re-measure `loop.test.mjs` alone; if it is under half its limit, record that in the closing report, else name it for
   the owner (splitting the file adds a Node file, which the baseline forbids).

## Verify

`node --test test/scripts/release-packaging.test.mjs` passes; the dispatched nightly run reaches the mutation step
(run id recorded).

## Rollback

Revert the phase commit.

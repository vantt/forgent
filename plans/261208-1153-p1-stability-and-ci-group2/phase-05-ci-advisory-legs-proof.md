# Phase 5: Pin the CI cross-OS legs as advisory

Row: p-jiiyn2oteu (already built; this phase adds the missing proof and the record). Capability: `code:implement`. Owning proof: new `test/repo/ci-workflow-advisory-legs.test.mjs` (no existing test reads the legs; `test/runner/frozen-judge.test.mjs` only classifies the file as frozen).

## Inputs
- `.github/workflows/ci.yml` lines 520-620 (`cross-os-macos`, `cross-os-windows`); read only, the file is a frozen CI config and is not edited here.
- `backlog/p-jiiyn2oteu-ci-runs-macos-and-windows-as-a-separate-non-blocking-stage-after-linux-so-feature-lanes-keep-moving-on-linux-while-platform-compatibility-is-fixed-ci-priority-high-owner-2026-12-04.md` (Notes of 2026-12-05) and the latest main run, `gh run view 47972350806 --json jobs`: both legs ran after `test` and failed at `cargo test`; Linux jobs failed on their own (p-sr2f5prpnl).
- The YAML door `src/util/yaml.mjs`; `test/repo/tracked-shell-scripts.test.mjs` as the sibling for file layout and helpers.
- `docs/platform/packaging-distribution/spec.md` (the CI and platform-support section; find it with `rg -n "cross-os|macOS|CI" docs/platform/packaging-distribution/spec.md`).

## Footprint
`test/repo/ci-workflow-advisory-legs.test.mjs`, `docs/platform/packaging-distribution/spec.md`, `backlog/p-jiiyn2oteu-ci-runs-macos-and-windows-as-a-separate-non-blocking-stage-after-linux-so-feature-lanes-keep-moving-on-linux-while-platform-compatibility-is-fixed-ci-priority-high-owner-2026-12-04.md`.

## Steps
1. Write one test titled "a cross-OS leg of the CI workflow can fail without failing the run or gating another job": parse `ci.yml` through the YAML door; for every job whose id starts with `cross-os-` assert `continue-on-error: true`, a `needs` that includes `test` and `rust-workspace`, and that no other job lists it in `needs`. State in the test comment why no existing test proves it.
2. Spec: add a short paragraph where platform support is described: the legs, that they are advisory (job-level `continue-on-error`, no branch protection requires them), that they start after the Linux jobs finish even when a Linux job failed (`if: !cancelled()`, chosen so a leg's result is always recorded; this differs from the row's "after the Linux stage passes" and is the recorded decision), the three open leg failures by row id, and that promoting a leg to required is the owner's pick when it is green on main.
3. Row: mark `done`, Notes line naming the test; the open leg failures stay on their own rows.

## Verify
`node --test test/repo/ci-workflow-advisory-legs.test.mjs` passes; flip `continue-on-error` in a scratch copy under `${TMPDIR:-/tmp}/fgos-work/` and see it fail (record this in the test's PR note, not in the repo). `node --test test/scripts/doc-health.test.mjs` passes.

## Rollback
Delete the test, revert the spec paragraph and the row line.

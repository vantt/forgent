# Phase 1: the macOS leg reaches the Node suite

## Inputs
- `.github/workflows/ci.yml`, job `cross-os-macos`.
- `origin/feat/macos-release-target`, commits `291bfeb06c`, `4e52a477cd`, `214926fe61` (CI lines) and `e4c83dd937`
  (addon load marker). Read them with `git show`. Take nothing else from that branch.
- `scripts/lib/release-artifact.mjs`, `nativeAddonComponent`; `scripts/lib/release-targets.mjs` (read only).
- `docs/platform/packaging-distribution/spec.md`, the entry "CI legs are advisory".

## Files it may write
`.github/workflows/ci.yml`, `packages/execution/node-addon/src/single_load.rs`, `scripts/lib/release-artifact.mjs`,
`test/distribution/native-addon.test.mjs`, `docs/platform/packaging-distribution/spec.md`.

## Steps
1. If the four commits are already on the target, skip steps 2 and 3.
2. In `ci.yml`, job `cross-os-macos` only, take the three commits' lines unchanged: the two crate exclusions with
   their comments, the two step time limits, and `FGOS_FULL_SUITE_QUEUE: 'off'` with its comment.
3. Take the `single_load.rs` change: create the state root with mode 0700 before it is resolved.
4. In `nativeAddonComponent`, drop the refusal for a host with no published release and name the component
   `${process.platform}-${process.arch}`, which is already the value for a published host and the value
   `scripts/lib/native-door.mjs` compares with. `manifestTargetForHost` documents that such a host still builds a tree
   for tests. `scripts/package-release-assets.mjs` keeps its own release-target check, so nothing new can be published.
5. Extend `test/distribution/native-addon.test.mjs` with one case: a host that is not in the release table gets a
   component named for itself. Pass platform and arch as parameters with defaults, as `gitCapabilitiesForHost` does.
6. Update the spec entry: the two new exclusions with their reasons, the step limits, and the queue switch.

## Verify
`node scripts/run-tests.mjs test/distribution/native-addon.test.mjs test/repo/ci-workflow-advisory-legs.test.mjs` and
`fgos coding test run --base <branch point>` pass.

## Rollback
Revert the phase commit.

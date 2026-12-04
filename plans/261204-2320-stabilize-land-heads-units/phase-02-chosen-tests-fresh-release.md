# Phase 2: A land gate's named release-tree tests run on release artifacts of the candidate tree

Capability: `code:implement`. Row: `p-5l2evsjdew`.

**Hold:** writes `scripts/run-tests.mjs` and `test/scripts/run-tests.test.mjs`, which plan `261204-1134` phases 7 and 8
write. Lift once both have landed.

## Facts

`ensureReleaseArtifacts` (`scripts/run-tests.mjs:42-49`, `cargo build --release -p fgos -p fgctl -p fgos-node-addon`)
runs only from `queueAfterStaging` (:864-879). `runChosenTests` (:885-892), which the land gate reaches through
`{tests}` (`.fgos/config.yaml:332`, filled by `run_gates`, `packages/supervision/rust/src/land.rs:1349`), skips it, so
release-tree tests (`test/rust-host/fgctl-upgrade.test.mjs`, `fgctl-stage`, `fgctl-init`, `release-tree`) ran against
the shared land target's old binaries (ticket c-5450-1796380240057).

## Steps

1. `runChosenTests` builds the release artifacts (the same `ensureReleaseArtifacts`, no second builder) when any named
   file is a release-tree test, and only then; the set of release-tree tests is read from one place (the files that
   read `releaseOutputDir`), not a hand list.
2. A case in `test/scripts/run-tests.test.mjs`: a chosen run naming a release-tree test builds first; a chosen run
   naming only other tests does not build.

## Verify

`node --test test/scripts/run-tests.test.mjs` passes.

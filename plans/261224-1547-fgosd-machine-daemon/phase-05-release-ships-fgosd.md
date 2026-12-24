# Phase 05: The release ships fgosd and says when it was built

Section 6 "Nâng cấp"; assumption A1. Serves criterion 7 and the 5 MB row of criterion 15.

## Inputs

- Commit `74d794cee4` (how `fgctl` joined the release) for the file set; `packages/distribution/rust/src/manifest.rs`
  (`EntriesInfo`, `fgctl_file`, `binary_file`); release-manifest contract sections 9 and 10.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `EntriesInfo.fgosd: Option<String>` and `fgosd_file()`, with the rules of `fgctl_file`. Omitted when absent, so older manifests keep
   their digest. Prove that a reader without the field accepts a manifest that has it (serde ignores unknown entry names).
2. `build-rust-distribution.mjs`: stage `bin/fgosd`, name it in `entries.fgosd`, and write `sourceRevision` and `createdAt` from the
   HEAD commit of the packaged checkout. Outside a git checkout both are omitted. The same commit gives the same manifest.
3. Add `fgosd` to what the test harness builds and tracks (`scripts/run-tests.mjs`, `test-dep-recorder.mjs`, `depmap.rs`).
4. `ci.yml` and `release-assets.yml`: `check-glibc-ceiling.sh` covers `target/release/fgosd` too.
5. Extend `release-tree.test.mjs` and `schema_golden.rs`: entry, digest, mode, size at most 5 MB, both build fields, and a manifest without them.
6. Release-manifest contract: a section for `entries.fgosd` and one for the two build fields, saying who writes and who reads them.

## Verify

`cargo test --locked -p fgos-distribution`, `node scripts/run-tests.mjs test/rust-host/release-tree.test.mjs`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; the fields are optional for every reader.

# Phase 2 report: chosen tests build fresh release artifacts

## Change
- `scripts/run-tests.mjs`: `runChosenTests` takes an `artifacts` option (default: the existing `ensureReleaseArtifacts`, no second builder). It calls it once, before `runSelectedTests`, when any chosen file reads `releaseOutputDir` as code (`readsReleaseOutputDir`: lexed source, so the word in a string or comment does not count; relative imports followed transitively with a visited set; the defining module `scripts/build-rust-distribution.mjs` is not itself a match). Other chosen runs build nothing.
- `test/scripts/run-tests.test.mjs`: new case "a chosen run builds the release artifacts only when it names a release-tree test" (plain-only run: 0 builds; direct reader: 1 build; reader through two helper modules: 1 build; word only in a string/comment: 0; import cycle: 0).

## Verify
- `node --test --test-name-pattern=chosen test/scripts/run-tests.test.mjs`: 2 pass, 0 fail (new case and the existing chosen-files case).
- Full `node --test test/scripts/run-tests.test.mjs`: 69 pass, 6 fail. All 6 fail on sandbox filesystem errors (`EROFS: mkdtemp '/var/tmp/fgos-test-fixtures-XXXXXX'`, one ENOENT under `/tmp`), in fixture-root and signal-kill tests that do not touch `runChosenTests`. They need a writable `/var/tmp`; re-run the full file outside the sandbox to confirm green.

## Files now marked release-tree (checked over every `test/**/*.test.mjs`)
- test/rust-host/: closing-block, fgctl-init-activation, fgctl-init-download-sources, fgctl-init-download, fgctl-init-preflight-tail, fgctl-init, fgctl-stage, fgctl-uninstall, fgctl-upgrade, release-tree (closing-block, fgctl-init-activation, -download, -download-sources, -preflight-tail and fgctl-uninstall reach it through `fgctl-init-fixture.mjs`)
- test/event-store/v-spawn-bench.test.mjs (through `scripts/event-store/v-spawn-bench.mjs`)
- `test/scripts/run-tests.test.mjs` is not marked: its fixture text sits in strings.

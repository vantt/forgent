# Phase 2 report: chosen tests build fresh release artifacts

## Change
- `scripts/run-tests.mjs`: `runChosenTests` takes an `artifacts` option (default: the existing `ensureReleaseArtifacts`, no second builder). It calls it once, before `runSelectedTests`, when any chosen file reads `releaseOutputDir` (`readsReleaseOutputDir`, a content check, no hand list). Other chosen runs build nothing.
- `test/scripts/run-tests.test.mjs`: new case "a chosen run builds the release artifacts only when it names a release-tree test" (plain-only run: 0 builds; run naming a release-tree file: 1 build).

## Verify
- `node --test --test-name-pattern=chosen test/scripts/run-tests.test.mjs`: 2 pass, 0 fail (new case and the existing chosen-files case).
- Full `node --test test/scripts/run-tests.test.mjs`: 69 pass, 6 fail. All 6 fail on sandbox filesystem errors (`EROFS: mkdtemp '/var/tmp/fgos-test-fixtures-XXXXXX'`, one ENOENT under `/tmp`), in fixture-root and signal-kill tests that do not touch `runChosenTests`. They need a writable `/var/tmp`; re-run the full file outside the sandbox to confirm green.

## Note
Files that only import the fixture (`fgctl-init-fixture.mjs`) without naming `releaseOutputDir` themselves are not detected; the four tests named in the plan all name it directly.

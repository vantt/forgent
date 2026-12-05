---
id: p-5l2evsjdew
title: "A land gate with --test files runs release-tree tests against a stale release fgctl/fgos: runChosenTests never rebuilds the release artifacts"
status: done
priority: P1
area: unplaced
created: 2026-12-04
createdBy: lead:fgos-3f2a@fg-server2
---

# Why

scripts/run-tests.mjs calls ensureReleaseArtifacts only on the full-suite queue path (queueAfterStaging); runChosenTests, which the land gate uses for named --test files, skips it. Release-tree tests (test/rust-host/fgctl-upgrade.test.mjs) then run against whatever target/release binaries the shared land target already holds. On 2026-12-04 tier-9 phase 3's new fgctl refresh test failed in the land gate with main's old behaviour (ticket c-5450-1796380240057, log .fgos/runtime/land/land-2020668-1796380351796520381-2.log), while fgos release check on the same tip rebuilt the binaries and passed it (c-10105-1796381341328). A lead must drop the test from --test to land, so the land proves less than it claims.

# Done when

A land gate that names a release-tree test runs it against release artifacts built from the candidate tree (or refuses by name that it cannot), shown by a test in the run-tests owning test file.

# Notes

Found by the tier-9 lead (plans/261204-0915-tier-9-surface/reports/lead-261204-1901-wave-2-lands.md).

2026-12-05, plan 261204-2320: `runChosenTests` in `scripts/run-tests.mjs` takes an `artifacts` option that defaults to the existing `ensureReleaseArtifacts` and calls it once before `runSelectedTests` when any chosen file reads `releaseOutputDir` as code (lexed source, so the word in a string or comment does not count; relative imports followed transitively); a chosen run that names none builds nothing. Owning test "a chosen run builds the release artifacts only when it names a release-tree test" in `test/scripts/run-tests.test.mjs` (2937106e93).

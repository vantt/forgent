# Phase 04: Node tests run in a confined head

Row: p-sqoycz664j. Capability: `code:implement`.

## Inputs

- Evidence: `plans/261208-1813-confinement-live-after-rc/reports/live-rows-supervisor.md`, `live-rows-secretary.md`,
  `no-cage-baseline.md` (EROFS on `.fgos/runtime/git-addon/<id>/…tmp`, then `git-addon-unavailable`).
- `scripts/run-tests.mjs` (the npm test runner; "no test was run" at line ~1055), `scripts/lib/git-addon-stage.mjs`,
  `scripts/lib/native-door.mjs`.
- `docs/platform/packaging-distribution/spec.md` 2026-12-16 entry (release ships no Node; scripts load the addon
  through the dev manifest).

## Footprint

`scripts/run-tests.mjs`, `scripts/lib/git-addon-stage.mjs`, `scripts/lib/native-door.mjs`,
`test/git/native-load.test.mjs`, `test/scripts/run-tests.test.mjs`, `changelog.d/confined-node-tests.md`.

## Steps

1. Reproduce: run the smoke with `.fgos/runtime` read-only (a read-only bind or `chmod` on a temp copy of the
   project); record the exact failure.
2. Stage the addon where a confined head can write (the cage's writable temp, `TMPDIR`), or load it in place without
   a staging write; pick the one with no new path the cage must grant.
3. Make the runner exit non-zero whenever no test ran, in every head (the secretary's exit 0 hid it).
4. Owning tests: the smoke under a read-only runtime directory runs its tests; a run with zero tests exits non-zero.

## Verify

`npm test -- test/scripts/check-decision-citation-drift.test.mjs` passes (26 tests) and the two owning tests pass;
`fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green. The live rerun in confined heads is criterion 6, done in phase 11.

## Rollback

Revert the phase commit.

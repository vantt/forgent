# Phase 04: A run with no test fails

Row: p-sqoycz664j. Capability: `code:implement`.

## Inputs

- Evidence: `plans/261208-1813-confinement-live-after-rc/reports/live-rows-supervisor.md`, `live-rows-secretary.md`,
  `no-cage-baseline.md` (EROFS on `.fgos/runtime/git-addon/<id>/…tmp`, then `git-addon-unavailable`).
- `scripts/run-tests.mjs` (the npm test runner; "no test was run" at line ~1055), `scripts/lib/git-addon-stage.mjs`,
  `scripts/lib/native-door.mjs`.
- `docs/platform/packaging-distribution/spec.md` 2026-12-16 entry (release ships no Node; scripts load the addon
  through the dev manifest).

- Validation report `reports/validator-261220-0037-plan-validation.md`, finding 4: the smoke now passes inside a
  confined head (26/26); the addon stage reuses a fresh staged addon since commit `ad62ba4457`.

## Footprint

`scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`, `changelog.d/confined-node-tests.md`.

## Steps

1. Find every path in `scripts/run-tests.mjs` where no test file reaches `node --test` (addon unavailable, host
   unavailable, limit supervisor failed, an empty selection) and make each end with a non-zero status and one line
   naming why. The secretary's run of 2026-12-08 exited 0 with "no test was run".
2. Owning test in `test/scripts/run-tests.test.mjs`: a run whose addon cannot load exits non-zero and names it.
3. Do not change the addon staging: it already works in a cage (finding 4).

## Verify

`npm test -- test/scripts/run-tests.test.mjs` passes, and `npm test -- test/scripts/check-decision-citation-drift.test.mjs`
still passes (26 tests);
`fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green. The live rerun in confined heads is criterion 6, done in phase 11.

## Rollback

Revert the phase commit.

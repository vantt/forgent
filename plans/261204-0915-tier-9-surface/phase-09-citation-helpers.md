# Phase 9: The decision-citation helpers leave the scripts directory

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Scan defect D-T9-4 (p-t2dhvgxby5, the addon build line, moved to `261204-1134-tiers-0-8-late-rows` phase 9 with the other `git-addon-stage.mjs` fixes) (an upward import from work-state, T8,
into an unowned script).

## Inputs

- `plan.md` Outcome 9, criterion 10.
- `scripts/check-decision-citation-drift.mjs` (exports `isDLocalId`, `collectWideSourceFiles`,
  `findWideCitationFindings`, used by `src/state/retrospective-doors.mjs:23` and `bin/fgos.mjs:1805`; `runCli` near 357;
  `ensureAddonForScript` near 422).
- `test/node-files-baseline.txt` (no new Node file); `packages/git/contracts/mutation-census.v1.json` pins the script
  path, which does not change.
- Tests: `test/scripts/check-decision-citation-drift.test.mjs`, `test/state/decision-relation.test.mjs`.

## Files it may write

`scripts/check-decision-citation-drift.mjs`, `src/state/retrospective-doors.mjs`, `bin/fgos.mjs`,
the two tests above, its report.

## Steps

1. Move the three helpers into `src/state/retrospective-doors.mjs` (an existing file); the script imports them from
   there and keeps its CLI. `bin/fgos.mjs` imports them from `src/state/`. No new file.
2. Move the helpers' tests with them only if the owning test file changes; otherwise point the imports.

## Verify

`node --test test/scripts/check-decision-citation-drift.test.mjs test/state/decision-relation.test.mjs`;
`rg -n 'check-decision-citation-drift' bin src` finds nothing. Pass condition: criterion 10.

## Rollback

Revert the phase's merge commit.

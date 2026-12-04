# Phase 9: The decision-citation helpers leave the scripts directory

Capability: `code:implement`. Wave 1. Row: `p-t2dhvgxby5`; scan defect D-T9-4 (an upward import from work-state, T8,
into an unowned script).

## Inputs

- `plan.md` Outcome 9, criterion 10.
- `scripts/check-decision-citation-drift.mjs` (exports `isDLocalId`, `collectWideSourceFiles`,
  `findWideCitationFindings`, used by `src/state/retrospective-doors.mjs:23` and `bin/fgos.mjs:1805`; `runCli` near 357;
  `ensureAddonForScript` near 422).
- `scripts/lib/git-addon-stage.mjs` near 187 (`ensureAddonForScript`, `captureStderr: true`, prints no build line).
- `test/node-files-baseline.txt` (no new Node file); `packages/git/contracts/mutation-census.v1.json` pins the script
  path, which does not change.
- Tests: `test/scripts/check-decision-citation-drift.test.mjs`, `test/state/decision-relation.test.mjs`,
  `test/distribution/native-addon.test.mjs`.

## Files it may write

`scripts/check-decision-citation-drift.mjs`, `src/state/retrospective-doors.mjs`, `bin/fgos.mjs`,
`scripts/lib/git-addon-stage.mjs`, the three tests above, its report.

## Steps

1. Move the three helpers into `src/state/retrospective-doors.mjs` (an existing file); the script imports them from
   there and keeps its CLI. `bin/fgos.mjs` imports them from `src/state/`. No new file.
2. `ensureAddonForScript` prints one line before it builds the addon (stderr), and stays silent on reuse. Test it.
3. Move the helpers' tests with them only if the owning test file changes; otherwise point the imports.

## Verify

`node --test test/scripts/check-decision-citation-drift.test.mjs test/state/decision-relation.test.mjs
test/distribution/native-addon.test.mjs`; `rg -n 'check-decision-citation-drift' bin src` finds nothing. Pass
condition: criterion 10.

## Rollback

Revert the phase's merge commit.

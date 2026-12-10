# Phase 6: Integration: full gate, recall gate, spec numbers

## Inputs

- The landed branches of phases 2 to 5; `reports/measure-authority-recall.md` (phase 1).
- Plan acceptance criteria 1 to 10 and 13.

## Footprint

`plans/261210-1810-semantic-search-space/reports/integration.md`, `docs/platform/semantic-search/spec.md` (numbers only).

## Steps

1. In a linked worktree at the integrated tip, run `fgos release check --worktree <path>` (host step).
2. Ask the supervisor for a quiet window (host step), let the `doc-locate` space rebuild, run
   `npm run fgos:dev -- doc locate --eval` and record top 3 / top 10 for both sets (criterion 3).
3. Run every acceptance command of criteria 1, 2, 4, 6, 8 and record its output.
4. Record the test binary size of `fgos` before (base) and after.
5. Write phase 1's first-query times and per-worktree finding into the semantic-search spec (criterion 13).
6. List any criterion not met: `core` ones go to the run-time ask rule; `debt-ok` ones go to the closing report's
   `## Named debt` with their row id.

## Verify

Pass: the release check is green, the eval numbers are at or above the pinned ones, and the report holds the output
of every acceptance command.

## Rollback

Nothing to revert here; a failure points to the phase whose branch to revert.

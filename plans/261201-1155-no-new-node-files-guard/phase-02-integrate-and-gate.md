# Phase 2: Integrate and gate

Capability: `code:test`. Wave 2, after phase 1.

## Inputs

- The phase 1 branch; `plan.md` criteria 1-4.

## Files it may write

`plans/261201-1155-no-new-node-files-guard/reports/**`.

## Steps

1. Merge the phase branch into an integration worktree on current main. If main gained or lost a tracked `.mjs`
   under `src/` or `scripts/` since phase 1's base, the check names it; send the list fix back to phase 1's branch
   (its footprint) and merge again.
2. The lead runs `fgos release check --worktree <integration worktree>`.
3. Record each criterion with its command and result in a closing report.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.

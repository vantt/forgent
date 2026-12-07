# Phase 7: Integration, full gate and close

Capability: `code:implement`. Depends on phases 1 to 6.

## Inputs

`plan.md` (acceptance criteria 1 to 11), each phase's commit on main or its branch, and the six rows plus the bound row
`p-izacbgl3ou` under `plans/backlog/`.

## Files

`plans/261207-1726-clear-landing-and-release-blockages/reports/**` and the seven row files listed in the plan
footprint (the land door closes them; nothing edits them by hand).

## Steps

1. Merge every phase branch not yet on main into one integration worktree.
2. Run the full gate: `fgos release check --worktree <integration worktree>`. A red check names its tests (unit-runs
   phase 10). Fix in the owning phase's branch and run the gate again.
3. Write `reports/closing.md`. For each acceptance criterion, give the test that proves it and its result. Record
   criterion 11 (the two leftover bench units on fg-server2) as named debt if no release carrying phase 4 has run
   doctor yet, and ask the secretary to open its row.
4. Land the integration branch with `plan.md` set to `status: done` in the same land. The door closes the rows cited in
   `source` (phase 1 relies on this order). Never set a row `done` by hand.

## Verify

`fgos release check --worktree <path>` is green, and after the land `plans/backlog.md` shows the seven rows `done`.

## Rollback

Revert the merge commit on main. Each phase also reverts on its own.

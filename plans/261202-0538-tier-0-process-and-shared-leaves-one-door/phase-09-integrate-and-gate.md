# Phase 9: Integrate, gate, close the rows

Parked: the full gate on main `b049745eb0` (ticket `c-10347-1796208574462`) is red on `npm test` (cargo green) and the run kept no output; lifts: supervisor (names the failing npm tests from `/tmp/r/fgos-test-run-*`, or clears `/tmp/r`), then the lead re-runs the gate. Rows are closed on branch `p09b` (`c9897990d2`) and land with the plan `done`.

Capability: `code:test`. Wave 3, after phases 1-8.

## Inputs

- The eight phase branches and their reports; `plan.md` criteria 1-12; the 17 rows in `source`.

## Files it may write

`plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/**` and the 17 row files under `plans/backlog/`
named in the plan's footprint (status only).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>`.
3. After land, read the `process-containment` workflow run on `windows-latest` for the landed commit (criterion 3).
   A red run is named debt with its log link.
4. Walk criteria 1-12 and record the command run and its result for each.
5. Set each source row to `done` with its commit, or leave it open with a named reason. A `debt-ok` criterion not
   met is named debt in the closing report, and the lead asks the secretary to open its row.
6. Write the tier-0 closing note against the discussion's §6 checks: every scanned item disposed, no tier-0 plan
   running without a lead, no unowned branch on tier-0 paths, owning tests green, doctor rows clean. Hand the
   component-authority gate check to 2A's result where 2A has landed.

## Verify

The gate passes on the integrated tree, and the report lists every criterion and row with its evidence.

## Rollback

Nothing to undo: this phase writes only its report and row statuses (revert the row commit if needed).

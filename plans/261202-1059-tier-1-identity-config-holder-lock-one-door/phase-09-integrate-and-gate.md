# Phase 9: Integrate, gate, close the rows

Capability: `code:test`. Wave 4, after phases 1-8.

## Inputs

- The eight phase branches and their reports; `plan.md` criteria 1-10; the 19 rows in `source`.

## Files it may write

`plans/261202-1059-tier-1-identity-config-holder-lock-one-door/reports/**` and the 19 row files under
`plans/backlog/` named in the plan's footprint (status only).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>`.
3. After land, read the `holder-lock-cross-platform` and `ci` workflow runs on `windows-latest` for the landed commit
   (criterion 4). A red run is named debt with its log link.
4. Walk criteria 1-10 and record the command run and its result for each.
5. Set each source row to `done` with its commit, or leave it open with a named reason. A `debt-ok` criterion not
   met is named debt, and the lead asks the secretary to open its row. Ask the secretary to open rows for D-T1-5
   (identity two-machine proof) and D-T1-6 (`config-format-legacy-json` to a failure once machines are converted),
   which have none.
6. List the RUL104 additions for the owner (p-umgnowaomw, p-jue66ckosx, p-gyn72duyeg, p-43k6sgxn66, p-8da4b370),
   each with its reason and benefit.
7. Write the tier-1 closing note against the discussion's §6 checks: every scanned item disposed, no tier-1 plan
   running without a lead, no unowned branch on tier-1 paths, owning tests green, doctor rows clean, and the
   component-authority gate clean on the tier's components.

## Verify

The gate passes on the integrated tree, and the report lists every criterion and row with its evidence.

## Rollback

Nothing to undo: this phase writes only its report and row statuses.

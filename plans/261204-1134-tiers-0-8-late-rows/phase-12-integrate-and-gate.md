# Phase 12: Integrate, gate, close the rows

Capability: `code:test`. Wave 3, after phases 1-11 and 13-17.

## Inputs

- `plan.md` Acceptance criteria 4, 6, 12 and 18, the Scope paragraphs (rows closed with evidence, dropped, kept open),
  Owner questions.
- Every phase report under `plans/261204-1134-tiers-0-8-late-rows/reports/`; `changelog.d/README.md`.

## Files it may write

`plans/261204-1134-tiers-0-8-late-rows/reports/**`, `changelog.d/**`, and the backlog row files in the plan's footprint.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`.
2. One `changelog.d/` fragment: worktrees share the land target; plan close lands leftover report files; the watcher
   reports a dead user manager; a slow or limited route gives a unit up and the next route gets it (as phase 17 applied).
3. Close each `source` row with its commit; close p-jsmlktofj4 with its evidence; set p-dc785743 dropped with
   `e999986332`; leave p-qetjbjkmwr open naming part 1; leave p-ufhofv22m3 open on criterion 18 until the later metrics window is recorded; set p-atqxw6gly4 and p-xfydaawll4 done only where the phase-17 report shows their done-when met, else add a Notes line naming what remains. Reopen any source row with a remainder in the same land.
4. Closing report: the debt-ok criteria (4, 6, 18) recorded or named as waits; the left-out table's state; the owner list
   with reason and benefit (RUL104); a note to the supervisor to run its host step once phase 6 is activated; the out fixes of the phase-16 list, handed to the secretary.

## Verify

The release check is green; `node scripts/plan-contract-check.mjs --plan plans/261204-1134-tiers-0-8-late-rows` passes.
Pass condition: criterion 12.

## Rollback

Revert the integration merge; the rows reopen with the revert.

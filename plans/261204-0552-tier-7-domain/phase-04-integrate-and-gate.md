# Phase 4: Integrate, gate, close the rows

Capability: `code:test`. Wave 3, after phases 1-3.

## Inputs

- `plan.md` criteria 3 and 6; phases 1-3 reports; the three source rows.

## Files it may write

`plans/261204-0552-tier-7-domain/reports/**`, `plans/backlog/p-asahmbn2zs-*.md`, `plans/backlog/p-radcgp44uv-*.md`,
`plans/backlog/p-pgmxt7n7hx-*.md`.

## Steps

1. Integrate the phase branches in one worktree and run the host step `fgos release check --worktree <integration
   worktree>` (lead).
2. Set each row `done` with its commit, or keep it open with a named reason.
3. Write the closing report: criterion 3's state (the first live run that wrote m4/m5 records, or the wait, as named
   debt with the secretary asked to open its row); the owner list of `plan.md` "Owner questions" with reason and
   benefit; the T8 and T9 handoffs of the left-out table.

## Verify

The release check is green. Pass condition: criterion 6.

## Rollback

Revert the row edits; the code phases revert by their own merges.

# Phase 11: Integrate, gate, close the rows

Parked: the release check is red only on the shared gate target (doc-test E0463 in fgos-agent-start-context, p-lw2ozhscp5 addon rebuilds); every code test green at 29404c5dcc; lifts: supervisor

Capability: `code:test`. Wave 5, after phases 1-10.

## Inputs

- `plan.md` criteria 3, 8, 10 and 14; every phase report; the source rows and the closed-with-evidence rows of
  `plan.md` Scope.

## Files it may write

`plans/261204-0825-tier-8-delivery/reports/**` and the backlog rows named in this phase's footprint row of `plan.md`.

## Steps

1. Integrate the phase branches in one worktree and run the host step `fgos release check --worktree <integration
   worktree>` (lead).
2. Set each source row `done` with its commit, or keep it open with a named reason. Close p-u4gmg3dqfx after one
   `fgos supervisor plans` read shows no unreadable plan; close STR73, p-po4nkcyzfq, and p-pijh7txeft and p-qvgaqip4tj
   (unless phase 4 fixed a real warning) with their evidence. Keep p-g7yn3j7q4x open for parts 1 and 3. Record
   p-47dtc3qfi5 if a real release ran, otherwise keep it open.
3. If the active land door still closes every `source` row on plan done (phase 3 not yet activated), reopen in the
   same land any row the report keeps open, and name it.
4. Write the closing report: the debt-ok criteria (3, 8, 10) as met or named debt with the secretary asked to open
   rows; the owner list of `plan.md` "Owner questions" with reason and benefit; the new row for the uncapped reads in
   `operation-choice.mjs`; the T9 handoffs.

## Verify

The release check is green. Pass condition: criterion 14.

## Rollback

Revert the row edits; the code phases revert by their own merges.

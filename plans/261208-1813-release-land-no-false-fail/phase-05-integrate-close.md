# Phase 5: Integrate, full gate and row closes

Capability: `code:test`. Depends on phases 1-4. Wave 2.

## Inputs
- The branches or commits of phases 1-4, the four rows `plans/backlog/p-7pkr6ojufv-*.md`, `p-7ww4jlg745-*.md`,
  `p-em5ihsb2mq-*.md`, `p-mkhfs6wwbx-*.md`, and the reports of phases 1 and 2.

## Footprint
`plans/261208-1813-release-land-no-false-fail/reports/closing.md` and the four backlog rows above.

## Steps
1. Merge the phase branches in one integration worktree; the gate must also hold on a tree that has only some phases.
2. Run `fgos release check --worktree <integration worktree>` (lead). Pass condition: green, ticket id recorded in
   `reports/closing.md`. A failure that names holder-lock round 13, a git-timeout or an unnamed file in a land is a
   regression of this plan: fix in the owning phase, never retry blindly.
3. Land the plan-done commit with `fgos land --paths` naming `plans/261208-1813-release-land-no-false-fail/**` (the new rule:
   the reports land because the directory glob is named).
4. Close the rows in the same land, each citing its fixing commit; a row whose criterion ended as named debt (criterion 5
   or criterion 2 without a reproduction) stays open with the numbers, and the closing report says so.
5. `reports/closing.md`: per criterion pass or debt, the release check ticket, the four row dispositions, the rc request
   line the supervisor uses. Ask the supervisor for the rc build only through the plan's host step.

## Verify
`fgos release check` green on the integrated tree; `npm test` and `cargo test --workspace` green through that gate.

## Rollback
`git revert` the closing land; the code phases revert independently.

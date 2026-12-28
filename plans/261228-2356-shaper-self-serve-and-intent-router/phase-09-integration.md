# Phase 9: Integration, land and close

Capability: `code:test`. Criteria: all, on the merged tree.

## Inputs
- The plan branch with phases 1 to 8 merged; `domains/coding/AGENTS.md`, Pre-land verification.

## Files
The plan directory and the changelog fragment. A defect goes back to the phase that owns the file.

## Steps
1. Merge main, run `verify.regenerate.run`, commit.
2. `fgos workflow compile --check`, and the tests each criterion names, once on this tree.
3. A red team from another provider than the authors: settle or ready without the owner; land over another's discussion; two shapers on one
   item; text lost in a refresh. Each finding gets a disposition.
4. Changelog fragment. Then the verify below and the one land.
5. Closing report: evidence per criterion; what is left as debt. Open one row for a live look, owner `supervisor`, due 24 hours after the release
   that carries this is active: a real shaper on a row, one split, one refresh, and the share of `unclear` verdicts before and after.

## Verify
`fgos coding verify --base main --worktree <plan-branch worktree>` right before the land. Pass: `passed` is true.

## Rollback
`plan.md`, Risks and rollback.

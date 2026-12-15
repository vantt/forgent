# Phase 4: docs, integration and the closing gate

## Inputs

- `plan.md` of this directory and the phase 1 to 3 branches and reports.
- `docs/platform/supervision/spec.md`, "Plan close and the landed branch"; `docs/platform/work-state/spec.md`, "The door" and
  "Render and reverse load"; the decision-history section of each.

## Files it may write

The footprint of phase 4 in `plan.md`. `.agents/skills/**`, `plugins/fgOS/skills/**` and the mutation census are generated.

## Steps

1. Merge the phase branches into one integration worktree.
2. Docs: in the supervision spec, which plans a land closes rows for, and refuse against hold. In the work-state spec, the
   `plan-closed` condition and when `set --status done` is accepted. One decision-history line in each, with the rejected
   alternatives by name.
3. Skills: in `plan-contract.md` (`keepOpen`) and `fgos-lead/SKILL.md` (step 6 and the fast lane), say that `keepOpen` must be on
   main before the plan is set `done`, because any portfolio land may render `done` and close the rows.
4. Add the changelog fragment, beginning `- Fixed:`.
5. Run the land-ready close step of `domains/coding/AGENTS.md`, commit, then run the gate below.
6. Land the branch. Set the plan `done` only after the land.
7. Closing report: ask the secretary for one follow-up row for criterion 9, owner supervisor, pointing at the list in
   `reports/rows-under-done-plans.md`. This plan's own close runs on the old release, so p-5lz7q2w5ub will still read open.

## Verify

```bash
cargo test -p fgos-work-item
cargo test -p fgos-supervision --test land
cargo test -p fgos --test backlog_door --test session_write_publish
node scripts/test-affected.mjs run --base <branch point>
fgos release check --worktree <path>
```

Pass: no red that the branch point does not also have, and criteria 1 to 8 each have evidence in the closing report.

## Rollback

Revert the merge commit.

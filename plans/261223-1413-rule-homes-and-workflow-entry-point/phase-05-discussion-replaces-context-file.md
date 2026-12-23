# Phase 5: The discussion replaces CONTEXT.md

Capability: code:implement

## Inputs

- Discussion §3 rows 6, 9, 12 and D1; the placement table of phase 1; the shaping skills as phase 4 left them.
- Every hit of `git grep -n 'CONTEXT\.md' -- core domains`, and the skills `fgos-coding-planning`,
  `fgos-coding-validating` and `fgos-coding-implement` with their references and task-specs.

## Files it may write

The footprint of phase 5 in `plan.md`.

## Steps

1. Planning, validating, implement and their references: the path through `plans/<dir>/` is the only path. Delete the item
   path that wrote `docs/history/<feature>/CONTEXT.md` and `plan.md` there.
2. Keep each rule of the item path that still holds (split specs, capability names, the risk map) by moving it to the plan
   path. The removal table in the commit body names every rule that goes and why.
3. `shape-plan.md`, `implement-item.md`, `answer-question.md` and the remaining task-specs: input is the settled discussion
   and the plan; a gap found while planning goes back to the discussion.
4. In `fgos-coding-validating` remove the ban on a second reader; how many readers a plan has is the workflow's to say. Keep the
   section "No claimed item: the plan path" and its four checks: it becomes the only path.
   No coding text asks for the `validateApprove` gate any more, because it belonged to the item path: remove it from that skill, its
   `references/gate-auto-approve-mechanics.md` and `validate-plan.md`. First confirm with `git grep validateApprove -- core domains`
   that no caller is left. The door keeps the gate in code (row `p-j25efa44vd`); the evidence lines of the workflow files that
   name it are corrected in phase 10.
5. `planner.yaml`: cite the discussion's decision, not `CONTEXT.md`. Clean the shared fragments, the worktree-safety unit, the
   `runner.yaml` comments and the clarifying and routing skills. Refresh the planner goldens by hand and name the change in
   `goldens/NOTES.md`.

## Verify

`node --test test/setup/packaged-definitions.test.mjs test/skills/*.test.mjs`, `cargo test -p fgos-agent-start-context`, then
`fgos coding test run --base <commit before this phase>`. Green except rendered copies.
`git grep -n 'CONTEXT\.md' -- core/skills core/agents domains/coding` finds no live instruction.

## Rollback

Revert the phase commit.

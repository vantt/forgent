# Phase 4: One `shape`, and the discussion replaces CONTEXT.md

Capability: code:implement

## Inputs

- Discussion §3 rows 6 to 9, 12, 16, 19, 20 and §6 "Một tên `shape`".
- `domains/coding/skills/fgos-coding-exploring/**`, `fgos-coding-shaping/SKILL.md`, `core/skills/fgos-shaping/SKILL.md`.
- Every hit of `git grep -nE 'fgos-coding-exploring|lock-decisions|contextApprove|CONTEXT\.md|exploring' -- core domains`.
- The placement table of phase 1.

## Files it may write

The footprint of phase 4 in `plan.md`.

## Steps

1. Move three things into `fgos-shaping` or its coding overlay, whichever the six questions name: the three filters for a
   question (does it change the result, is there evidence, can it be answered); how a gap found while planning is repaired,
   now in the discussion; refreshing the value facts. A D-ID is minted only after a point held over more than one round.
2. Delete `fgos-coding-exploring` and the task-spec `lock-decisions`. Write the task-spec `shape-discussion`: input an open
   discussion, output the same discussion `settled` with outcome, constraints, non-goals and marked criteria. The owner's
   agreement to settle is the acceptance; there is no gate.
3. `shape.yaml`: stage, step and phase `shape`; skill `fgos-coding-shaping`; operation `shape-discussion`; evidence is the
   settled discussion. `registry.yaml`: rename the `exploring` edges to `shape`. `plan.yaml`: the evidence of
   `decisions-locked` is the settled discussion. Run `npm run build:domains`.
4. Planning, validating, implement and their references and task-specs: the plan path through `plans/<dir>/` is the only
   path; delete the item path that wrote `docs/history/<feature>/CONTEXT.md` and `plan.md`. Keep a rule of the item path
   that still holds (split specs, capability names) by moving it to the plan path. Update `shape-plan.md` to match.
5. `fgos-coding-discovering`: where plan `261222-1720` has already changed its text, keep that text. Otherwise only remove
   the instruction to write `CONTEXT.md`; the owner question in its step 5 belongs to that plan.
6. `fgos-shaping`: the step that creates a discussion opens or names the source row first (`fgos backlog add`, then `source`).
   `planner.yaml`: no `CONTEXT.md`, no exploring skill. Update the placeholder persona, clarifying, researching, routing,
   the shared fragments, `runner.yaml` comments, the test comment, the runner and dashboard specs and the reading map.
7. In `fgos-coding-validating` remove the ban on a second reader; how many readers a plan has is the workflow's to say.
8. Refresh the goldens of the changed personas by hand and name the change in `goldens/NOTES.md`.

## Verify

`node --test test/setup/packaged-definitions.test.mjs test/skills/*.test.mjs test/scripts/build-domain-registry.test.mjs`,
`cargo test -p fgos-agent-start-context -p fgos-workflow`, then `fgos coding test run --base <commit before this phase>`. Green except
rendered copies. `git grep -nE 'fgos-coding-exploring|lock-decisions|CONTEXT\.md' -- core domains` finds no live instruction.
The commit body holds the removal table.

## Rollback

Revert the phase commit.

# Phase 4: Integration and close

Capability: code:test

## Inputs

- `plan.md`, and the plan branch with phases 1 to 3 merged.
- `domains/coding/AGENTS.md`, Pre-land verification.

## Files this phase may write

`plans/261222-1404-fast-lane-writes-code-unattended/reports/**`. Generated files are rebuilt by `verify.regenerate`.

## Steps

1. Rebase the plan branch on main, regenerate, commit what changed.
2. Run the verify commands below on the combined tree.
3. Land the plan branch. The plan changes contracts and execution paths, which are high-risk classes; each is named in the
   footprint, so the land should not ask for merge consent. If it asks, answer nothing yourself: report it.
4. Write `reports/lead-<stamp>-closing.md` (path from `fgos convention path`): evidence per criterion, and per row:
   `p-xwdn7jbma3` and `p-huxlfxjbmv` by phase 2, `p-b2of3fofdk` and `p-kijsxfuiy5` by phase 3, `p-3garyquwvj` by
   `df9d7b71d1` and its test `the_validate_plan_task_spec_example_passes_the_reality_gate_shape_check`.
5. Name criterion 10 as the one follow-up: row `p-blfp65bwfp`, owner supervisor, due 24 hours after the release that
   carries this plan is activated. List it under `## Named debt`. The measured row must need a code-writing worker.

## Verify

`fgos coding verify --base main`, then `fgos release check --worktree <plan worktree>`. Pass: verify is green and the
check reports `noNewRed`.

## Rollback

Revert the plan's merge commit on main.

# Phase 1: Execute fast-lane row p-fbk5t3w4it

Parked 2026-12-22 on plan 261222-1329-fast-p-szbeke5db4. The census is stale since 7515ddf621, which changed core/skills/fgos-coach/SKILL.md and core/skills/fgos-supervisor/SKILL.md without regenerating it. That plan's approved scope and landed footprint name packages/git/contracts/mutation-census.v1.json, and its mandatory pre-land regenerate step rewrites the whole file, so its land fixes this row. A separate case would need an owner frame approval (8 runs, 3 writing) for the same bytes.

After the lift: run `node --test test/setup/git-mutation-census.test.mjs` on origin/main. If it passes, close this plan without code. If it fails, or that plan is withdrawn, ask the owner to approve the frame that `fgos workflow propose` computes from `slices.json`, then run the slice in worktree 261222-1406-fast-p-fbk5t3w4it-plan (branch fast-p-fbk5t3w4it/plan, no commits yet).

## Inputs

- `plans/261222-1406-fast-p-fbk5t3w4it/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-fbk5t3w4it` (`fgos backlog show p-fbk5t3w4it --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

`plans/261222-1406-fast-p-fbk5t3w4it/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-fbk5t3w4it --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261222-1406-fast-p-fbk5t3w4it --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Run one implementation unit in the phase worktree for `p-fbk5t3w4it`'s Done when.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:261222-1406-fast-p-fbk5t3w4it#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261222-1406-fast-p-fbk5t3w4it --status done` (the next checkpoint closes `p-fbk5t3w4it`).
7. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:261222-1406-fast-p-fbk5t3w4it --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261222-1406-fast-p-fbk5t3w4it --reason "fast-lane-escalated p-fbk5t3w4it: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

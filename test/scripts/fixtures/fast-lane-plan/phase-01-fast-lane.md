# Phase 1: Execute fast-lane row p-abcdef2345

## Inputs

- `plans/fast-lane-plan/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-abcdef2345` (`fgos backlog show p-abcdef2345 --json`).
- `domains/coding/AGENTS.md` and `domains/coding/skills/fgos-coding-delivering/references/fast-lane.md`.

## Files this phase may write

`plans/fast-lane-plan/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-abcdef2345 --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen fast-lane-plan --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Write the slice list and propose it (`fgos workflow propose`, Per wave step 2), then open ONE case with `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, run the proposed plan check first, then one implementation unit in the phase worktree for `p-abcdef2345`'s Done when. A `blocked` plan check escalates (step 7). Admission to the fast lane approved this frame: ask the owner nothing.
4. The review seat of that `reviewed` unit is the one review. Call a `code-reviewer` subagent only for a part of the branch diff (`git diff origin/main...HEAD`) that no reviewed unit judged; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:fast-lane-plan#phase-1 --status done` and the plan `done` with `fgos backlog set plan:fast-lane-plan --status done` (the next checkpoint closes `p-abcdef2345`).
7. Escalate if blocked (a `blocked` plan check, `fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:fast-lane-plan --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:fast-lane-plan --reason "fast-lane-escalated p-abcdef2345: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

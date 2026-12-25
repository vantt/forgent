# Phase 1: Execute fast-lane row p-ieeze5slnl

## Inputs

- `plans/261224-1758-fast-p-ieeze5slnl/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-ieeze5slnl` (`fgos backlog show p-ieeze5slnl --json`).
- `domains/coding/AGENTS.md` and `domains/coding/skills/fgos-coding-delivering/references/fast-lane.md`.

## Files this phase may write

`plans/261224-1758-fast-p-ieeze5slnl/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-ieeze5slnl --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261224-1758-fast-p-ieeze5slnl --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Write the slice list and propose it (`fgos workflow propose`, Per wave step 2), then open ONE case with `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, run the proposed plan check first, then one implementation unit in the phase worktree for `p-ieeze5slnl`'s Done when. A `blocked` plan check escalates (step 7). Admission to the fast lane approved this frame: ask the owner nothing.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:261224-1758-fast-p-ieeze5slnl#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261224-1758-fast-p-ieeze5slnl --status done` (the next checkpoint closes `p-ieeze5slnl`).
7. Escalate if blocked (a `blocked` plan check, `fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:261224-1758-fast-p-ieeze5slnl --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261224-1758-fast-p-ieeze5slnl --reason "fast-lane-escalated p-ieeze5slnl: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

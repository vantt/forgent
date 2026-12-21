# Phase 1: Execute fast-lane row p-j5xazjxf7x

Parked 2026-12-21 on supervisor: seat-cannot-link-ort; the change is complete and green outside the seat but uncommitted in worktree /home/vantt/projects/forgent-worktrees/261221-1051-fast-p-j5xazjxf7x-plan (see reports/lead-261221-1136-fast-lane-parked-seat-cannot-link-ort.md).

## Inputs

- `plans/261221-1051-fast-p-j5xazjxf7x/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-j5xazjxf7x` (`fgos backlog show p-j5xazjxf7x --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

`plans/261221-1051-fast-p-j5xazjxf7x/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-j5xazjxf7x --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261221-1051-fast-p-j5xazjxf7x --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Run one implementation unit in the phase worktree for `p-j5xazjxf7x`'s Done when.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:261221-1051-fast-p-j5xazjxf7x#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261221-1051-fast-p-j5xazjxf7x --status done` (the next checkpoint closes `p-j5xazjxf7x`).
7. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:261221-1051-fast-p-j5xazjxf7x --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261221-1051-fast-p-j5xazjxf7x --reason "fast-lane-escalated p-j5xazjxf7x: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

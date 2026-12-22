# Phase 1: Execute fast-lane row p-pabnpvvakr

Parked 2026-12-22 on q-ldsbvej2cn: the owner approves the case frame and the validateApprove grant, because `fgos workflow propose` answers host-output-unreadable through the lead socket (rows p-huxlfxjbmv, p-xwdn7jbma3). No code is written. The slice brief is `slices.json`; worktree /home/vantt/projects/forgent-worktrees/261222-1141-fast-p-pabnpvvakr-p01, branch fast-p-pabnpvvakr/p01.

## Inputs

- `plans/261222-1141-fast-p-pabnpvvakr/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-pabnpvvakr` (`fgos backlog show p-pabnpvvakr --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

`plans/261222-1141-fast-p-pabnpvvakr/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-pabnpvvakr --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261222-1141-fast-p-pabnpvvakr --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Run one implementation unit in the phase worktree for `p-pabnpvvakr`'s Done when.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:261222-1141-fast-p-pabnpvvakr#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261222-1141-fast-p-pabnpvvakr --status done` (the next checkpoint closes `p-pabnpvvakr`).
7. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:261222-1141-fast-p-pabnpvvakr --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261222-1141-fast-p-pabnpvvakr --reason "fast-lane-escalated p-pabnpvvakr: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

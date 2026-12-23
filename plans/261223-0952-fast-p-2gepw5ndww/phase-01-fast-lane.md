# Phase 1: Execute fast-lane row p-2gepw5ndww

Parked: duplicate of plan 261223-0936-fast-p-k3wbwxevmc (row p-k3wbwxevmc), running on fg-server since 02:36Z: same rustfmt fix of apps/fgos/src/wiring/head_session/stop.rs, and its footprint also carries the mutation census. Lifts: 261223-0936-fast-p-k3wbwxevmc. When it is done, check `cargo fmt --all --check` on main: if it exits 0, there is nothing left to implement here.

## Inputs

- `plans/261223-0952-fast-p-2gepw5ndww/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-2gepw5ndww` (`fgos backlog show p-2gepw5ndww --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

`plans/261223-0952-fast-p-2gepw5ndww/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-2gepw5ndww --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261223-0952-fast-p-2gepw5ndww --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Write the slice list and propose it (`fgos workflow propose`, Per wave step 2), then open ONE case with `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, and run one implementation unit in the phase worktree for `p-2gepw5ndww`'s Done when. Admission to the fast lane approved this frame: ask the owner nothing.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:261223-0952-fast-p-2gepw5ndww#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261223-0952-fast-p-2gepw5ndww --status done` (the next checkpoint closes `p-2gepw5ndww`).
7. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:261223-0952-fast-p-2gepw5ndww --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261223-0952-fast-p-2gepw5ndww --reason "fast-lane-escalated p-2gepw5ndww: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

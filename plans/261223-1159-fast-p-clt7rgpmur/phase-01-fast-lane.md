# Phase 1: Execute fast-lane row p-clt7rgpmur

## Inputs

- `plans/261223-1159-fast-p-clt7rgpmur/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-clt7rgpmur` (`fgos backlog show p-clt7rgpmur --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

`plans/261223-1159-fast-p-clt7rgpmur/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-clt7rgpmur --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261223-1159-fast-p-clt7rgpmur --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Write the slice list and propose it (`fgos workflow propose`, Per wave step 2), then open ONE case with `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, and run one implementation unit in the phase worktree for `p-clt7rgpmur`'s Done when. Admission to the fast lane approved this frame: ask the owner nothing.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. The pane cases of `terminal-fallback.test.mjs` skip inside every cage. The supervisor's head is caged too and cannot run them (its answer to event `ed795184d084d0dd`, 2026-12-23 13:04), so after the rebase the lead runs them through the one host door it holds: `fgos release check --worktree <phase worktree>`. It is run here only as the evidence of criterion 1 for these cases, not as a closing gate, which a fast plan does not have. Executor: lead. Evidence: the ticket log's lines for this file, with status and duration, in `plans/261223-1159-fast-p-clt7rgpmur/reports/`. No land before the three-candidate case ran (not SKIP) and passed on its first run.
6. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
7. Set phase 1 `done` with `fgos backlog set plan:261223-1159-fast-p-clt7rgpmur#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261223-1159-fast-p-clt7rgpmur --status done` (the next checkpoint closes `p-clt7rgpmur`).
8. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:261223-1159-fast-p-clt7rgpmur --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261223-1159-fast-p-clt7rgpmur --reason "fast-lane-escalated p-clt7rgpmur: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

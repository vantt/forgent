# Phase 1: Execute fast-lane row p-ul4fzg7m7f

Parked: .fgos/config.yaml is skip-worktree and absent in the phase worktree, and neither the worker nor the lead can restore it; lifts: supervisor.

## Inputs

- `plans/261215-1738-fast-p-ul4fzg7m7f/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-ul4fzg7m7f` (`fgos backlog show p-ul4fzg7m7f --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

`plans/261215-1738-fast-p-ul4fzg7m7f/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-ul4fzg7m7f --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261215-1738-fast-p-ul4fzg7m7f --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Run one implementation unit in the phase worktree for `p-ul4fzg7m7f`'s Done when.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Land with `fgos land <branch> --test <path>...` naming the proved tests (do not run `fgos release check --worktree`).
6. Set phase 1 `done` and plan status `done` with `fgos land --paths` (closing `p-ul4fzg7m7f`).
7. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos land --paths`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261215-1738-fast-p-ul4fzg7m7f --reason "fast-lane-escalated p-ul4fzg7m7f: <rule>; worktree <path>"`.

## Verify

`fgos land <branch> --test <path>...` passes on the branch with the tests named for the change.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

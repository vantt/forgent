# Phase 1: Execute fast-lane row p-oly34yhexh

## Inputs

- `plans/261229-1230-fast-p-oly34yhexh/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-oly34yhexh` (`fgos backlog show p-oly34yhexh --json`).
- The workflow `coding/fix-fast` (`fgos workflow show coding/fix-fast`), `domains/coding/AGENTS.md` and `domains/coding/skills/fgos-coding-delivering/references/fast-lane.md`.

## Files this phase may write

`plans/261229-1230-fast-p-oly34yhexh/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show p-oly34yhexh --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261229-1230-fast-p-oly34yhexh --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Do `p-oly34yhexh`'s Done when yourself on the plan branch, in the plan-branch worktree `261229-1230-fast-p-oly34yhexh-plan` you were started with: no worker, no case, no plan check, no phase branch. Commit with `fgos session save`.
4. One review by a model other than yours, at the rigor the workflow's `review-item` declares; it also answers whether the job is still fast. Run at most one fix round for blocking findings, and have a reviewer read that diff too.
5. Run the pre-land verification of `domains/coding/AGENTS.md`, then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:261229-1230-fast-p-oly34yhexh#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261229-1230-fast-p-oly34yhexh --status done` (the next checkpoint closes `p-oly34yhexh`).
7. Escalate if the job is no longer fast (`fast-lane-not-small`, an owner question, a new command, contract, config key, permission or rule, or a blocking finding left after the fix round): set the plan `withdrawn` with `fgos backlog set plan:261229-1230-fast-p-oly34yhexh --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261229-1230-fast-p-oly34yhexh --reason "fast-lane-escalated p-oly34yhexh: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.

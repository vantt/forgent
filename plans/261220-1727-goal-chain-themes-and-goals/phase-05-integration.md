# Phase 05: Integration: combined gate

Capability: `code:test`. Runs on the plan branch after phases 01 to 04 are merged into it.

## Inputs

- `plan.md` Acceptance criteria 1 to 5 and 7 (criterion 6 is the secretary's live proof after release).
- The phase reports and commits on the plan branch.

## Footprint

`plans/261220-1727-goal-chain-themes-and-goals/reports/integration-261220-1727.md`.

## Steps

1. Re-run each phase's verify on the combined tree.
2. Check criteria 1 to 5 and the repo part of 7 one by one, recording the command and its output line in the report.
3. Run the closing gate (host step of the lead): `fgos release check --worktree <plan-branch worktree>`; record
   `noNewRed` and label any red that also fails at the branch point as trunk red, raised per the closing rule.
4. Record in the report the secretary's follow-ups: criterion 6 (goal 1 and its 26 rows, after the release) and the
   `p-rmyasec76q` host step; if either is not done at close, name it under `## Named debt` and add its row to `keepOpen`.

## Verify

The report shows every criterion checked and `noNewRed: true`.

## Rollback

Nothing to undo; the report only records.

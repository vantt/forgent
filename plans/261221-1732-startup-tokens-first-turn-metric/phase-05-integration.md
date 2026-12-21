# Phase 05: Integration and closing gate

All criteria. Runs on the plan branch after phases 01 to 04 are merged into it.

## Inputs

- `plan.md` (criteria, Unattended run, Risks).
- The merged plan branch worktree.

## Files it may write

`plans/261221-1732-startup-tokens-first-turn-metric/reports/closing-report.md`.

## Steps

1. Refresh the plan branch against main by the domain doctrine, then run
   `fgos release check --worktree <plan-branch worktree>` and read `noNewRed`.
2. Run `npm run fgos:dev -- metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json`
   in the worktree. It answers on what the lead's cage can see, possibly nothing. This proves the definition runs on
   the merged tree without `unmeasured`; it is not the baseline.
3. Write the closing report: evidence per criterion, and the one named live-proof follow-up. Criterion 4, owner
   supervisor:
   - after a release carrying this plan is active, run
     `fgos metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json` on fg-server;
   - write `reports/baseline-startup-tokens.md` with each persona's sample size, the cached/uncached split, the
     composed estimate (bytes ÷ 4, marked estimated) and the remainder per match group, and the count per match
     rule;
   - if `plain` shows 0 sessions while `~/.claude/projects` holds transcripts of this project, the owner runs the
     same argv once with `! fgos metrics query …` (plan § Risks).

   Ask the secretary to open that row.
4. Land the plan branch: `fgos land startup-tokens-first-turn-metric/plan`.

## Verify

`fgos release check --worktree <plan-branch worktree>` answers `noNewRed: true`.

## Rollback

Revert the land commit on main.

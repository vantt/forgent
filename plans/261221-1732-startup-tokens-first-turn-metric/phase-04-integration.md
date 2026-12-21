# Phase 04: Integration and closing gate

All criteria. This phase runs on the plan branch after phases 01 to 03 are merged into it.

## Inputs

- `plan.md` (criteria, Unattended run).
- The merged plan branch worktree.

## Files it may write

`plans/261221-1732-startup-tokens-first-turn-metric/reports/closing-report.md`.

## Steps

1. Refresh the plan branch against main by the domain doctrine, then run
   `fgos release check --worktree <plan-branch worktree>` and read `noNewRed`.
2. Run `npm run fgos:dev -- metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json`
   inside the worktree. It answers on whatever transcripts the lead's cage can see, maybe none. This proves that the
   definition runs on the merged tree without `unmeasured`; it is not the baseline.
3. Write the closing report: evidence per criterion, and the one named live-proof follow-up. Criterion 4, owner
   supervisor: after a release carrying this plan is active, run
   `fgos metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json` on fg-server and
   write `reports/baseline-startup-tokens.md` with each persona's sample size, cached/uncached split, composed
   estimate (bytes ÷ 4, marked estimated) and remainder. Ask the secretary to open that row. Name any worker-start
   `launch` follow-up phase 01 recorded.
4. Land the plan branch: `fgos land startup-tokens-first-turn-metric/plan`.

## Verify

`fgos release check --worktree <plan-branch worktree>` answers `noNewRed: true`.

## Rollback

Revert the land commit on main.

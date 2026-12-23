# Phase 3: Integration and close

Capability: code:test

## Inputs

- `plan.md` and the merged results of phases 1 and 2 on the plan branch `owner-questions-name-the-machine/plan`.
- `domains/coding/AGENTS.md`, section Pre-land verification.

## Files this phase may write

`packages/git/contracts/mutation-census.v1.json` (generated) and this plan's `reports/`.

## Steps

1. Rebase the plan branch on main, run `verify.regenerate.run` from `.fgos/config.yaml`, commit what it changed.
2. Check the phases against each other: every program-written question of phase 2 passes the rule of phase 1, and the
   dashboard fixture has the field names the CLI prints. The crates' tests do not cross this boundary, so run the
   built binary (`npm run fgos:dev -- questions --json`) and ask one question of each kind in a scratch repository with its
   own state root, never in this project's store.
3. Run `fgos coding verify --base main`, then the closing gate `fgos release check --worktree <plan worktree>`.
4. Land with `fgos land owner-questions-name-the-machine/plan`.
5. Write the closing report in `reports/` with the evidence for each criterion.

## Verify

`fgos coding verify --base main` passes and `noNewRed` is true in the release check. Pass: each criterion of `plan.md` has
its evidence in the closing report.

## Rollback

Revert the land commit on main.

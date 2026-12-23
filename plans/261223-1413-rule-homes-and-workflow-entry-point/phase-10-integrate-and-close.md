# Phase 10: Integrate, try a workflow edit, close

Capability: code:implement

## Inputs

- The plan branch with phases 8 and 9 merged; the criteria in `plan.md`; the removal tables in the phase commits.
- `domains/coding/AGENTS.md`, pre-land verification.

## Files it may write

The footprint of phase 10 in `plan.md`.

## Steps

1. Run `npm run build:domains`, then `verify.regenerate.run` from `.fgos/config.yaml`; commit what changed.
2. Workflow edit trial (criterion 14): on a scratch commit change the order and text of one real coding workflow and one route
   row, rebuild the domain file, run `cargo test -p fgos-workflow -p fgos` and
   `node --test test/setup/packaged-definitions.test.mjs test/workflow/*.test.mjs` side by side, and write the diff and the
   output to `reports/workflow-edit-trial.md`. Then drop the scratch commit.
3. Read `deliver.yaml`, `plan.yaml`, `shape.yaml` and `investigate.yaml` with `fgos-quality-check`, by a session that did not
   write them. Fix blocking findings through the phase that owns the file.
4. Check every criterion of `plan.md` with its command. The closing report lists the evidence, the lines for criterion 5, the
   final size, and the live proof of criterion 16 as one follow-up owned by the supervisor, due 24 hours after the release
   is activated; the secretary opens its row.
5. Extend the changelog fragment: bugs are investigated on their own, and a stale plan goes back to planning.
6. The lead runs the pre-land verification, the closing gate and the last land, then closes the plan.

## Verify

`fgos coding verify --base main`, then `fgos release check --worktree <path>`: green, `noNewRed` true.

## Rollback

`git revert` of the last land. The first land stays.

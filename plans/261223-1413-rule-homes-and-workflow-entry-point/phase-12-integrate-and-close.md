# Phase 12: Integrate, try a workflow edit, close

Capability: code:implement

## Inputs

- The plan branch with phases 10 and 11 merged; the criteria in `plan.md`; the removal tables in the phase commits.
- `domains/coding/AGENTS.md`, pre-land verification.

## Files it may write

The footprint of phase 12 in `plan.md`.

## Steps

1. Run `npm run fgos:dev -- workflow compile`, then `verify.regenerate.run` from `.fgos/config.yaml`; commit what changed. The same unit runs
   `fgos coding verify --base main` in its seat, under the rule of phase 9 step 2. In the workflow spec
   update the paragraph that says `propose` needs a judge and a validate activity.
2. Workflow edit trial (criterion 14): on a scratch commit change the order and text of one real coding workflow and one route
   row, and add one read-only operation under a writing role with an existing proof kind and its task-spec; rebuild the domain file, run `fgos coding test run --base <the commit before it>`, plus
   `cargo test -p fgos-supervision -p fgos-coding` and `node --test test/cli/fgos-workflow-propose.test.mjs` where that run did
   not select them, and write the diff and the
   output to `reports/workflow-edit-trial.md`. Then drop the scratch commit.
3. Read `deliver.yaml`, `plan.yaml`, `shape.yaml` and `investigate.yaml` with `fgos-quality-check`, by a session that did not
   write them. Fix blocking findings through the phase that owns the file.
4. Check every criterion of `plan.md` with its command. The closing report lists the evidence, the lines for criterion 5, the
   final size, and the live proof of criterion 16 as one follow-up owned by the supervisor, due 24 hours after the release
   is activated; the secretary opens its row.
5. Extend the changelog fragment: bugs are investigated on their own, and a stale plan goes back to planning.
6. The lead runs the pre-land verification, the closing gate and the last land, then closes the plan.

## Verify

The verify of step 1, then `fgos release check --worktree <path>`: green, `noNewRed` true.

## Rollback

`git revert` of the last land. The two earlier lands stay.

# Phase 5e: review, reject, catchup and promote-to-component deleted

Status: done.

Close note (2026-12-15). Deleted: the use cases `src/verbs/merge/{review,reject,catchup,promote-to-component}.mjs`, the promote engine and preflight (`src/runner/promote-engine.mjs`, `promote-preflight.mjs`), their arms in `bin/fgos.mjs`, their routes and manifest entries, and their rows in the component model. Retired tests, all for removed behaviour (nothing ported): `test/verbs/merge/catchup.test.mjs`, `test/runner/promote-engine.test.mjs`, `test/runner/promote-preflight.test.mjs`, `test/cli/fgos-review-pr-precedence.test.mjs`, the review, reject, catchup and promote cases of `test/cli/fgos-merge.test.mjs`, `test/direct/fgos-merge.test.mjs`, `test/direct/merge-gate.test.mjs`, `test/cli/fgos-post-merge-3.test.mjs`, `test/cli/fgos-post-merge-4.test.mjs`, and the promote case of `test/runner/land-vs-manual-commit.test.mjs` (the Land cases of that file stay). Catch-up lives in `fgos land --catch-up` and `fgos resync-worktree`. The Rust host tests that used `review` as their sample payload verb now use `context-render`. Left for later phases: `src/state/cleanup-harness.mjs` (still called by `bin/fgos.mjs` and `src/state/cleanup-pool.mjs`), the exports only the removed verbs called (`reviewDiff` in `src/runner/merge.mjs`, `createGitHubPR` in `src/runner/github-adapter.mjs`, `collectReviewTrace` in `src/report/item-trace.mjs`, `isCheckoutDirty` in `src/runner/worktree.mjs`), the skill text that names `fgos catchup` (`core/skills/_shared/catchup-self-recovery.md` and the approve and merge skills that 5f retires), and the catch-up and review sections of the runner specs.

Layer: T7 Work (runner). Size: 0.5 agent session(s). Depends on: 5d. Wave 26.

Retires: routes `review`, `reject`, `catchup`, `promote-to-component`.

Vectors: none to record (side branch `plan/harden-next-round-side` at abdb57f75d). This phase only deletes Work verbs (decision 78: delete Work, port none) and names no record-before-delete step or contract path; the native owners it names already hold the behaviour.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-runner.md §4 S2a

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/verbs/merge/review.mjs`
- `src/verbs/merge/reject.mjs`
- `src/verbs/merge/catchup.mjs`
- `src/verbs/merge/promote-to-component.mjs`
- `src/state/cleanup-harness.mjs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/cli/`
- `test/verbs/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `test/architecture.test.mjs`
- `changelog.d/261214-2000-harden-5e.md`

## Steps

1. Delete `review`, `reject`, `catchup` (superseded by `land --catch-up`, `resync-worktree`) and `promote-to-component` (unused), with `cleanup-harness.mjs` once its last caller goes.
2. Retire their tests (behaviour removed or owned natively, named in the commit); edit `command-routes.json` and `command-manifest.json`; one `changelog.d/261214-2000-harden-<phase>.md` fragment naming each removed verb and its native door.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm test`
- run-one `test/rust-host/command-routes.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.

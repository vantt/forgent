# Phase 5e: review, reject, catchup and promote-to-component deleted

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (runner). Size: 0.5 agent session(s). Depends on: 5d. Wave 26.

Retires: routes `review`, `reject`, `catchup`, `promote-to-component`.

Vectors: none to record (side branch `plan/harden-next-round-side` at 5b7f89e5bc). This phase only deletes Work verbs (decision 78: delete Work, port none) and names no record-before-delete step or contract path; the native owners it names already hold the behaviour.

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

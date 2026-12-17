# Phase 3: Integration, registry note and close

Rows: p-ldv3buicjb (residue), the umbrella p-3ulx4375vx. Size: half an agent session. Wave 2. Depends on phases 1 and 2.

## Inputs

- `reports/planner-261216-2358-leftover-reconciliation.md` (every row's disposition and backlog action).
- `packages/holder-lock/contracts/lock-registry.v1.json` rows `state` (note rewritten by `c59e306753`) and
  `porting-events` (note still `v1 source: src/state/porting-store.mjs`); `docs/platform/holder-lock/spec.md` §15
  ("The registry rows `state` and `porting-events` ... stay, so a record an older release left behind is still read,
  judged and cleaned").
- `e12649b6f1` message, "Follow-ups" (the porting-events resource has no user any more).
- Phase 1's `reports/query-breakdown.md` and phase 2's `reports/main-traffic-week.md`.

## Files it may write

packages/holder-lock/contracts/lock-registry.v1.json (the `porting-events` row's `note` only),
plans/261216-2346-work-item-leftovers-after-harden/reports/integration.md,
plans/261216-2346-work-item-leftovers-after-harden/reports/closing-report.md.

## Steps

1. Rewrite the `porting-events` row's `note` in the shape of the `state` row: the hot record
   `<fgosDir>/locks/porting-events.hot`, no writer since the porting log moved to the distill skill (`e12649b6f1`),
   the row kept so a record an older release left is still judged and cleaned. Change nothing else in the row.
2. On the plan branch with phases 1 and 2 merged, run the closing gate
   `fgos release check --worktree <plan-branch worktree>` and record in `reports/integration.md` its result against
   the branch point, naming any trunk red it saw (and raising it per the standing rule).
3. Re-check the three close dispositions on main after land point 2 (`git ls-files 'src/*' 'bin/*'` prints nothing,
   `grep -c '"legacy-cli"' packages/host-runtime/contracts/command-routes.json` prints 0, no file outside `plans/`
   cites `p-wqd7c2tfii`) and write `reports/closing-report.md`: per row the disposition, evidence and the exact backlog
   action for the secretary (from the reconciliation report, updated with phase 1 and 2 results); under
   `## Named debt`, criterion 3 if still to be measured (owner fg-server2) and criterion 4 if missed, each naming its
   row; add those rows to `keepOpen` in the plan frontmatter before the plan goes `done`.

## Verify

- `cargo test -p fgos-holder-lock`
- `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" test/holder-lock/registry-contract.test.mjs test/holder-lock/hot-lock-contract.test.mjs`
- `node scripts/test-affected.mjs run --base <branch point>`
- `fgos release check --worktree <plan-branch worktree>` shows no new red against the branch point (criterion 6)

## Rollback

`git revert` of the phase commit; the reports are plan-dir files.

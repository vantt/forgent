# Phase 5r: Program close and integration

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: Program close and integration. Size: 0.5 agent session(s). Depends on: 5q, 1h, 4h. Wave 38.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- plan.md acceptance 1–11
- every layer close report
- `reports/phase-00-recount.md`

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `plans/261124-1026-harden-next-round/reports/program-close.md`
- `plans/261124-1026-harden-next-round/reports/phase-00-recount.md`

## Steps

1. Run every program acceptance command (6–10) on the combined branch and record the output.
2. Close or decline each H1–H7, C5 item with its source; refresh the one-door map.
3. List debt as `## Named debt` (backlog ids) and the `[core][live-proof: fg-server2]` follow-ups for fg-server2.
4. Net Δ for the program.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `reports/program-close.md` carries the sections above
- `npm test` and `cargo test --workspace` show no new red against the branch point

## Rollback

Revert the report commit.

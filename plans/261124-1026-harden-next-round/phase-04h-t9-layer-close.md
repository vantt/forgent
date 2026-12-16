# Phase 4h: T9 layer close

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T9 (close). Size: 0.5 agent session(s). Depends on: 4a, 4g. Wave 18.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- `reports/phase-00-recount.md` §1, §3, §5
- the commits of 4a–4g

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `plans/261124-1026-harden-next-round/reports/phase-04h-close.md`

## Steps

1. Recount and write the before/after table for the T9 rows; refresh their §3 rows.
2. Close or decline the H2/H3 items assigned to T9 (`reports/phase-00-recount.md` §5) with sources.
3. Net Δ per language; owner ideas; live-proof items (doctor wall time is measured by fg-server2).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `reports/phase-04h-close.md` carries the sections above
- `npm test` and `cargo test --workspace` show no new red

## Rollback

Revert the report commit.

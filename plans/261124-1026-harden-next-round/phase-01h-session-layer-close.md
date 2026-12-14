# Phase 1h: Session layer close

Layer: T2–T3 session (close). Size: 0.5 agent session(s). Depends on: 1g, 2. Wave 9.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- `reports/phase-00-recount.md` §1, §3, §5
- the commits of 1a–1g and 2

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `plans/261124-1026-harden-next-round/reports/phase-01h-close.md`

## Steps

1. Recount the layer (Node files and lines, routes, door rows, the session bridges) and write the before/after table.
2. Refresh the §3 rows of the layer in the close report; confirm H6 and the delete-guard part of H7 closed.
3. Net Δ per language with `git diff --shortstat` over the layer commits; name the deletion that pays for any increase.
4. List the owner ideas the layer met (RUL104) and the `[core][live-proof: fg-server2]` items for fg-server2.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `reports/phase-01h-close.md` carries the four sections above
- `npm test` and `cargo test --workspace` show no new red against the branch point

## Rollback

Revert the report commit.

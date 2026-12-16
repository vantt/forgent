# Phase 2: T8 supervision: inline plan sections into the plan check

Layer: T8 supervision. Size: 0.25 agent session(s). Depends on: 0. Wave 2.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §4 F, (c)
- src/portfolio/plan-sections.mjs
- scripts/plan-contract-check.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `scripts/plan-contract-check.mjs`
- `src/portfolio/`
- `test/node-files-baseline.txt`
- `plans/261124-1026-harden-next-round/reports/phase-02-close.md`

## Steps

1. Inline the 82 lines of `src/portfolio/plan-sections.mjs` into `scripts/plan-contract-check.mjs` (its only importer, `rg -n plan-sections` to confirm) and delete `src/portfolio/`.
2. Remove its line from `test/node-files-baseline.txt`. The `src/portfolio/` path in `components.yaml` is dropped by 1a (same wave).
3. Write `reports/phase-02-close.md`: before/after (Node −82), no High finding, T8 closed (C5 was already fixed, `reports/phase-00-recount.md` §1).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- run-one `test/scripts/plan-contract-check.test.mjs` passes
- `node scripts/plan-contract-check.mjs --plan plans/261124-1026-harden-next-round` prints ok
- `cargo test -p fgos-supervision --test portfolio_verdict` passes

## Deviation (2026-12-14)

The `src/portfolio/` model path is dropped here, not in 1a: `fgos authority check --all` refuses a tracked file no
component owns, so the path goes in the commit that deletes the file. Footprint gains `components.yaml` and the
regenerated mutation census. Close report: `reports/phase-02-close.md`.

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.

# Phase 08: Integration: combined gate and the order report

Capability: `code:test`. Criteria 1 (combined), 12. Runs on the plan branch after phases 01-06 are merged into it.

## Inputs

- The plan branch with phases 01-06 merged; `plan.md` acceptance criteria 1-6, 9-11.
- Today's order on main: `fgos backlog query ready --json` and the supervisor pull (`fgos supervisor plans --json`) at
  the branch point; the new ones from the plan-branch build (`npm run fgos:dev -- backlog query order --json`).

## Footprint

`plans/261220-2125-one-value-order/reports/integration.md`,
`plans/261220-2125-one-value-order/reports/order-comparison.md`.

## Steps

1. Run the closing gate on the plan-branch worktree: `fgos release check --worktree <path>`; record `noNewRed` and any
   trunk red with its owner in `reports/integration.md`.
2. On the same store, compare the old and new orders: the first 20 items of each, the items whose place moved most,
   and the share of open rows each criterion reaches (goal, mission, tier, effort/risk, Done-when facet, unblocks,
   waiting); write `reports/order-comparison.md` (criterion 12, debt-ok).
3. Check criterion 1 by hand once on real data: `ready`, `order` and the pull agree in relative order; note it in the
   integration report.

## Verify

`fgos release check --worktree <plan-branch worktree>` answers `noNewRed: true`; both reports exist.

## Rollback

Nothing to undo: the phase writes reports only.

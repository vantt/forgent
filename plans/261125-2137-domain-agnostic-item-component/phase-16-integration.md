# Phase 16: Integration

Status: closing 2026-12-14, waiting on the closing gate (ticket c-21672-1797216947383). Criterion 6 closed as named debt by the owner's chat decision of 2026-12-14 09:58 (reports/query-bench.md, reports/lead-261214-0958-closing-report.md); criteria walk in reports/integration.md.

Planned as: Capability: code:test. Criteria: 6, 13, 17 (named debt), and the check of every other criterion.

## Inputs
- Every phase branch; plan.md acceptance criteria.

## Footprint
- `plans/261125-2137-domain-agnostic-item-component/reports/**`

## Steps
1. Merge the phase branches in wave order into one integration worktree.
2. Run `npm run build:skills` once if phase 10's skill edit is not yet rendered (phase 11 parked or landed first).
3. Run `npm test` and `cargo test --workspace`.
4. Bench criterion 6: for each of `ready`, `order`, `what-if <id>`, `stale-blocked`, 10 warm runs of `fgos backlog query ... --json` end to end over the portfolio at measurement time; write the command, every timing and the medians to `reports/query-bench.md`. A median over 100 ms fails the phase.
5a. (D2) Record criterion 17 as named debt with its measuring command (`git log origin/main --first-parent --since=<release date> --name-only`, classed as ds-aj3jnoasai §3 row 19) and the earliest date it can be measured.
5. Walk each acceptance criterion and name its proof (test name, file or report) in `reports/integration.md`.
6. Run `fgos release check --worktree <path>` (host step).

## Verify
All of step 3 green, every median in `reports/query-bench.md` at most 100 ms, `fgos release check` passes.

## Rollback
Nothing lands from this phase but reports; revert a failing phase's commits in reverse wave order.

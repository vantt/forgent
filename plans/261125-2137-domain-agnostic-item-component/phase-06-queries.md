# Phase 6: Queries over the view

Status: ready. Capability: code:implement. Decisions: D26 (a)-(b), D5, criterion 6, criterion 12.

## Inputs
- Phase 5's view type and `fgos-graph` (`packages/graph/rust/src/lib.rs`, `analyze_value`).
- The Node logic being replaced, read for behaviour only: `src/state/graph-metrics.mjs` (`staleBlocked`, `greedyTopUnblock`, `whatIf`, goal-scoped subsets), `src/state/frontier.mjs` readiness (minus the key chain, which is set C's).
- Row 50 of the discussion (portfolio size, current timings).

## Footprint
- `packages/work-item/rust/src/query/**`, `packages/work-item/rust/tests/query/**`, `packages/work-item/rust/benches/**`

## Steps
1. `ready`: items whose status is `todo`, whose `dependsOn` are all `done`/`delivered`, past `notBefore`, not over their `ceiling`; the order is a plain stated tie-break (created, then id); set C replaces the order, not the filter.
2. `order`: dependency layers of the open items through `fgos-graph`.
3. `what-if <id>`: items newly ready if `<id>` were done.
4. `stale-blocked`: `blocked` or `awaiting-human` items older than a threshold given as an argument (no new config key).
5. `top-unblock` and `goal <id>` scope (items whose goal is `<id>`, with `dependsOn` closure).
6. `goals`: the goal list in owner order with `reviewed` and active flag (criterion 12).
7. Every query returns only the rows asked for (ids and the fields named), never the whole view.
8. A bench over a synthetic view of 1000 items and 3000 links; record the numbers in the phase report.

## Verify
`cargo test -p fgos-work-item query` passes; `cargo bench -p fgos-work-item` shows each query under 10 ms in-process on the synthetic view (the 100 ms end-to-end target is phase 16's).

## Rollback
`git revert` the phase commit.

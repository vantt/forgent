# Phase 04: top-unblock and goal scope over the graph closure

Row: p-ma642qgxb6. Capability: `code:implement`. Decision: D2 (L10).

## Inputs

- Phase 01's `closure` and `descendant_counts` (contract `packages/graph/contracts/graph.v1.json`).
- Phase 02's `model/edges.rs` (`ordering_edges`).
- `packages/work-item/rust/src/query/unblock.rs`, its tests `tests/query/unblock.rs`, bench `benches/query.rs`.
- Callers to keep green: `packages/supervision/rust/src/pull_notice.rs` and the `pull_order` tests in
  `packages/supervision/rust/tests/`.

## Footprint

`packages/work-item/rust/src/query/unblock.rs`, `packages/work-item/rust/tests/query/unblock.rs`,
`packages/work-item/rust/benches/query.rs`.

## Steps

1. Replace `Dense` and both hand-written walks: `goal_scope` asks `closure(direction: ancestors)` from the goal's rows
   over `ordering_edges`; `top_unblock` asks `descendant_counts` over the open (and goal-scoped) items and keeps its
   greedy cover and tie-break unchanged.
2. Ordering kinds are now held `dependsOn`, `parent` and `waitsFor`.
3. Keep `Pick` and both signatures, so the door and `pull_notice.rs` need no change.
4. Tests in `tests/query/unblock.rs`: existing cases stay as they are (same picks on a `dependsOn`-only graph); add one
   case where a `waitsFor` and a `parent` edge change the count, and one where a proposed edge does not.
5. Bench: keep the thousand-item budget; record before and after in the phase result.

## Delivered as

`unblock.rs` has no walk of its own: `goal_scope` asks `closure`, `top_unblock` asks the graph's new `descendant_positions` (the index form of `descendant_counts`, added in `packages/graph/rust/src/analysis.rs` because the string form cost 19 ms on the thousand-row bench), through `model::edges::ordering_graph`, the one builder. `ordering_edges` now draws `parent` as the contract states it (the parent waits for its child), so a parent is freed by its children; the pre-write cycle check uses the same direction. `order` still leaves `parent` out. Bench (1000 rows, release, mean): top-unblock 2.6 ms before, 6.8 ms after; top-unblock with a goal 3.2 ms before, 6.9 ms after; goal 0.3 ms before, 2.3 ms after; all under the 10 ms budget. The goal's picks and the cycle case are unchanged (existing tests); one new case proves `waitsFor` and `parent` count and a proposed edge does not.

## Verify

`cargo test -p fgos-work-item query`, `cargo test -p fgos-supervision`, then
`fgos coding test run --base <branch point>`. Pass: green, and
`rg -n "stack.pop" packages/work-item/rust/src/query/unblock.rs` finds nothing.

## Rollback

Revert the phase commit; the old walk returns with it.

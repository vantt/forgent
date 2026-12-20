# Phase 01: Graph closure and redundant edges

Row: p-ma642qgxb6. Capability: `code:implement`. Decision: D2.

## Inputs

- `packages/graph/contracts/graph.v1.json` (edge kinds, `queries.cycle_through`, tie-break rules).
- `packages/graph/rust/src/analysis.rs`, `lib.rs`, `input.rs`, `output.rs`; tests in `packages/graph/rust/tests/graph.rs`.
- `docs/platform/graph/spec.md`.
- The hand-written walks this query replaces (read only): `packages/work-item/rust/src/query/unblock.rs`.

## Footprint

`packages/graph/rust/**`, `packages/graph/contracts/graph.v1.json`, `docs/platform/graph/spec.md`.

## Steps

1. Add query `closure` to the contract: input is the graph input plus `{ from: [ids], direction: "ancestors" |
   "descendants", within?: [ids] }`. Ancestors follow ordering edges in their direction (what the start waits on);
   descendants follow them backwards (what waits on the start). Only kinds with `orders: true` are walked. Output: the
   reached ids in input order, start ids excluded unless reached through another start. `within` limits the walk to a
   node subset. Refusal `closure-unknown-id`. Cost O(V+E) per call.
2. Add a batch form for the ranking caller: `descendant_counts { within? }` answering, for every node of `within`
   (default all), its descendant set inside `within`, so a greedy cover needs one call, not one per node. The answer
   stays a pure function of the input order (contract rule).
3. Add query `redundant_edges`: the ordering edges `{from, to, kind}` whose `to` is also reached from `from` by a path
   of length two or more; on a cyclic graph it answers null like `layers`. Ordered by from, to, kind.
4. Implement in `analysis.rs` over the adjacency already built for `cycle_through`; no second graph type.
5. Tests in `packages/graph/rust/tests/graph.rs`, one owning proof per query: ancestors and descendants over mixed
   kinds, `related` never walked, `within` respected, unknown id refused; a redundant edge found on a diamond with a
   shortcut, none on a tree, null on a cycle.
6. Document both queries and their limits in `docs/platform/graph/spec.md`.

## Verify

`cargo test -p fgos-graph` green, then `fgos coding test run --base <branch point>`. Pass: both green and the contract
JSON parses.

## Rollback

Revert the phase commit; no caller uses the queries before phase 04.

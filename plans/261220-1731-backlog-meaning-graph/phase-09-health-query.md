# Phase 09: Graph health query

Row: p-ma642qgxb6. Capability: `code:implement`. Decision: D2; use cases 15, 17.

## Inputs

- Phase 01's `redundant_edges`, phase 02's edges and proposed list, phase 04's closure use.
- Phase 03's baseline numbers (same definitions).

## Footprint

`packages/work-item/rust/src/query/health.rs`, `packages/work-item/rust/src/query/mod.rs`,
`packages/work-item/rust/tests/query/health.rs`, `packages/work-item/rust/tests/query/main.rs`,
`packages/work-item/contracts/backlog-door.v1.json`, `packages/host-runtime/contracts/command-routes.json`,
`packages/host-runtime/contracts/command-manifest.json`, `apps/fgos/src/wiring/backlog_door.rs`,
`apps/fgos/tests/backlog_door.rs`.

## Steps

1. `query::health(view, now)` answers: open rows, rows with no edge, `ready` rows with an open `related` neighbour,
   proposed edges waiting, stale proposed edges, redundant held edges (ids), and rows whose `supersedes` or proposed
   `mergedInto` points at a still-open row (split or merge candidates). Definitions match phase 03's baseline.
2. Door: `fgos backlog query health`; reads only. Contract, routes, manifest.
3. Tests in `tests/query/health.rs` on a fixed view; one wiring proof.

## Delivered as

Phase 03's baseline is not in yet, so the definitions are the ones in step 1 (each named in `query::Health`). A proposed edge's staleness needs the rows' text digest, which the host owns, so `query::health` takes the staleness test as a parameter. `redundant held edges` includes `parent` edges (a parent waits for its child) and is empty when the graph has a cycle.

## Verify

`cargo test -p fgos-work-item health` and `cargo test -p fgos --test backlog_door --test backlog_door_schema`, then
`fgos coding test run --base <branch point>`. Pass: green.

## Rollback

Revert the phase commit.

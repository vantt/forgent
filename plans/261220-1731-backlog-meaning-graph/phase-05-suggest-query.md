# Phase 05: Deterministic edge suggestions

Row: p-ma642qgxb6. Capability: `code:implement`. Decisions: D4, D5.

## Inputs

- Phase 03's signal table and bar (precision 0.6) in `reports/measure-candidates.md`; if phase 03 has not finished,
  build all four signals behind a one-line-per-signal list in code and trim it when the numbers land.
- Phase 02's relations and `model/edges.rs`; `query/mod.rs`; the door's query table in `backlog_door.rs`.

## Footprint

`packages/work-item/rust/src/query/suggest.rs`, `packages/work-item/rust/src/query/mod.rs`,
`packages/work-item/rust/tests/query/suggest.rs`, `packages/work-item/rust/tests/query/main.rs`,
`packages/work-item/contracts/backlog-door.v1.json`, `packages/host-runtime/contracts/command-routes.json`,
`packages/host-runtime/contracts/command-manifest.json`, `apps/fgos/src/wiring/backlog_door.rs`,
`apps/fgos/tests/backlog_door.rs`.

## Steps

1. `query::suggest(view, texts, id: Option<&str>)` returns candidate edges `{ from, to, relation, blocking, signal,
   evidence }`: an id named in text gives `related` (non-blocking); a directed phrase before an id ("waits for",
   "after", "blocked by", "replaces", and the Vietnamese "chờ", "sau", "thay") gives `dependsOn` or `supersedes`;
   a shared footprint path between rows cited by plans gives `related`; siblings of one parent with no order between
   them are reported as a hint, not an edge. Held or already-proposed edges are skipped. The crate reads no file: the
   host passes the texts.
2. Keep only signals that meet phase 03's bar.
3. Door: `fgos backlog query suggest [id]` answers `{ suggestions: [...] }`; reads only. Contract, routes, manifest.
4. Tests: each signal on fixed rows in `tests/query/suggest.rs`; one wiring proof that the query writes no event.

## Delivered as (facts changed on main)

Three signals ship: named id, directed phrase, unordered siblings (a hint with no relation, only when one row is asked about). The shared-footprint signal needs the plans' footprints passed in by the host and is left out until phase 03 shows its precision; `reads only` holds (`Door::suggest`, wiring proof in `apps/fgos/tests/backlog_door.rs`).

## Verify

`cargo test -p fgos-work-item suggest` and `cargo test -p fgos --test backlog_door --test backlog_door_schema`, then
`fgos coding test run --base <branch point>`. Pass: green.

## Rollback

Revert the phase commit.

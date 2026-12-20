# Phase 02: Typed edges with a proposed state

Row: p-ma642qgxb6. Capability: `code:implement`. Decisions: D1, D3, D5.

## Inputs

- `packages/work-item/rust/src/model/event.rs` (`Links`), `model/item.rs`, `model/view.rs` (fold),
  `model/checks.rs` (`check_relation` and its `cycle_through` use), `model/refusal.rs`, `query/ready.rs`,
  `query/order.rs`, `render/` (row frontmatter render of links).
- Door: `packages/work-item/contracts/backlog-door.v1.json` (`link`), `work-item-refusals.v1.json`,
  `packages/host-runtime/contracts/command-routes.json` and `command-manifest.json` (`backlog.link`),
  `apps/fgos/src/wiring/portfolio.rs` (flag parse), `backlog_host.rs`, `backlog_door.rs` (link events),
  `apps/fgos/tests/backlog_door.rs`, schema test `apps/fgos/tests/backlog_door_schema.rs`.
- Prior art: `be7a4596b0`, `a8ea376747`, `b30adcad8b` (how `discoveredFrom` was added through the one door).

## Footprint

`packages/work-item/rust/src/model/**`, `packages/work-item/rust/src/query/ready.rs`,
`packages/work-item/rust/src/query/order.rs`, `packages/work-item/rust/tests/model/**`,
`packages/work-item/rust/tests/query/ready.rs`, `packages/work-item/rust/src/render/**`,
`packages/work-item/contracts/backlog-door.v1.json`, `packages/work-item/contracts/work-item-refusals.v1.json`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`,
`apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/portfolio.rs`,
`apps/fgos/tests/backlog_door.rs`.

## Steps

1. Model: add to `Links` (serde default, skipped when empty) `waitsFor: Vec<String>`, `related: Vec<String>`,
   `supersedes: Option<String>`, and `proposed: Vec<ProposedEdge>` where `ProposedEdge = { relation, to, evidence,
   pairDigest }`; add optional evidence for held edges (`edgeEvidence: Vec<{ relation, to, evidence }>`). Fold them
   like the existing relations; an old event folds unchanged.
2. Add `model/edges.rs`: one builder `ordering_edges(view)` giving `{from, to, kind}` for held `dependsOn`
   (`depends-on`), `parent` (`parent-child`) and `waitsFor` (`waits-for`), and `related_edges(view)` for held
   `related`. `check_relation` and `query/order.rs` use it and lose their own edge lists.
3. Checks: a held or proposed `waitsFor` passes the cycle check like `dependsOn`; `--accept` re-runs the cycle check on
   the now-held edge; `related` and `supersedes` refuse self-reference only; `--accept` of an edge that is not proposed
   is refused `not-proposed` (new code, carries `relation` and the other row's id).
4. `ready`: an item is ready only when every held `dependsOn` and `waitsFor` row satisfies dependents. Proposed edges
   are never read by `ready`, `order` or `what-if`.
5. Door: `backlog link` gains `--waits-for`, `--related`, `--supersedes`, `--proposed`, `--evidence <text>` (one line,
   capped like a title), `--accept`. `--proposed` records the pair digest (sha256 of both rows' current text, as the
   add search reads it). `--remove` drops a held or a proposed edge. `backlog show` lists proposed edges with
   `stale: true` when a row's digest moved. Update contract, routes, manifest, refusals.
6. Render: **settled on delivery** - the new relations and the proposed list live in the event store and `backlog show`; the row file does not render them (a machine-proposed edge landing in git on every row file is the commit churn `writes-to-main` forbids, and the render round trip stays exact without it). A pair digest is sha256 of both rows' id and title, the text the view holds. `model::edges` builds `ordering_edges` and `related_edges`; `check_link` and `order` use it, and `parent` stays out of `order`.
7. Tests, one owning proof each: fold of the new fields and old-event compatibility in `tests/model/fold_replay.rs`;
   checks in `tests/model/checks.rs`; `ready` ignores proposed and honours held `waitsFor` in `tests/query/ready.rs`;
   one wiring proof in `apps/fgos/tests/backlog_door.rs` (propose, ready unchanged, accept, ready changes, show marks
   stale after a text edit).

## Verify

`cargo test -p fgos-work-item` and `cargo test -p fgos --test backlog_door --test backlog_door_schema` green, then
`fgos coding test run --base <branch point>`. Pass: all green; `query ready` on a copy of today's store gives the same
ids before and after.

## Rollback

Revert the phase commit. Events with the new fields are written to test stores only; no live store is written here.

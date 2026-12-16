# Phase 4: Pull order, one function

Status: ready (re-plan 2026-12-17: set A is done, no hold). Capability: code:implement. Decisions: D19, D20;
ds-3in4yb5thk D4 (no numeric score, computed at pull time), D6 (goal-less slot); criteria 6, 11, 12.

## Inputs
- Set A on main: `packages/work-item/rust` `View`, `Item` (`priority`, `goal`, `ceiling`, `created`,
  `links.depends_on`, `status`), queries `goals`, `top_unblock`, `what_if`; the root stage vocabulary
  (`work-item-vocabulary.v2.json` `rootStages`, lower case: `plan`, `execute`).
- For behaviour only (deleted, not ported): `frontier.mjs` `compareReadyOrder`, `impact.mjs` `rankImpact`.

## Footprint
`packages/supervision/rust/src/pull_order.rs` (new), `packages/supervision/rust/src/lib.rs`,
`packages/supervision/rust/Cargo.toml` (adds `fgos-work-item`), `packages/supervision/rust/tests/pull_order.rs` (new),
`packages/supervision/rust/tests/all.rs`, `Cargo.lock`.

## Steps
1. `pull_order(view, facts, stage) -> Pull`, pure over set A's view. `facts` names the flow targets (the items of
   `ready` and `running` plans), the items open incidents name, and `now`. Each `Pulled` carries the item id and a
   `why`: `p0`, `p0-dependency`, `flow-blocker` (with the items it blocks), `goal` (with the goal rank),
   `goal-less-slot` or `tie-break`.
2. Keys, in order, never stored and with no score: owner P0 with its open `dependsOn` closure just before it; flow-blockers
   (the open `dependsOn` closure of a flow target, or an item an open incident names), ties by `top_unblock` rank;
   one slot for the oldest goal-less item; owner goal order (active goals by `goalRank`), inside a goal unblockers first
   (`what_if` count); the rest by `created`, then id.
3. Only open items whose `ceiling` reaches `stage` are pulled (absent ceiling: none; D14).
4. The reminder facts, raised by no one here: `p0_over_flow_blockers` (a P0 placed while a flow-blocker is in the
   order, naming both) and `order_fights_graph` (a goal-ordered item placed before an open item it depends on).
5. Tests in `tests/pull_order.rs` (the owning proof).

## Verify
`cargo test -p fgos-supervision pull_order` passes.

## Rollback
`git revert` the phase commit.

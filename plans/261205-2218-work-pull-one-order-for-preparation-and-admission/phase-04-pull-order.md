# Phase 4: Pull order, one function

Hold (written as a hold, not a park: a parked phase blocks admission, backlog p-qo6dsjzbfu): do not start until `261125-2137-domain-agnostic-item-component` is `done`. Reads item ceiling, goals, P0 and graph queries through set A's crate `fgos-work-item`.

Status: parked. Capability: code:implement. Decisions: D19, D20; ds-3in4yb5thk D4 (no numeric score, computed at pull time), D6 (goal-less slot); criteria 6, 11, 12.

## Inputs
- Set A on main: `packages/work-item/rust` view and queries (`ready`, `top-unblock`, `what-if`, `goals`, goal scope; set A phase 6), item fields `priority` (P0 mark), `goal`, `dependsOn`, `ceiling`, links.
- The supervision queue (`packages/supervision/rust/src/queue.rs`): open incidents that name an item ref.
- `packages/supervision/rust/src/portfolio.rs` (`Plan`, statuses `ready`/`running`), and the land queue for "landing work".
- For behaviour only (not ported): `src/state/frontier.mjs` `compareReadyOrder`, `src/state/impact.mjs` `rankImpact`.

## Footprint
`packages/supervision/rust/src/pull_order.rs` (new), `packages/supervision/rust/src/lib.rs`, `packages/supervision/rust/Cargo.toml`, `packages/supervision/rust/tests/pull_order.rs` (new), `Cargo.lock`.

## Steps
1. Write `pull_order(view, plans, incidents) -> Vec<Pulled>`, a pure function over set A's view, the portfolio's plans and open incidents. `Pulled` carries the item id and a `why`: one of `p0`, `p0-dependency`, `flow-blocker{blocks: [...]}`, `goal{rank}`, `unblocker`, `tie-break` or `goal-less-slot`.
2. Keys, in order, never stored and with no score:
   1. owner P0, with the P0's open `dependsOn` closure placed just before it;
   2. flow-blocker, derived by the machine: an item that the graph shows blocks the item of a `running` or landing plan or of a `ready` plan, or that is linked to an open incident; ties are broken by how much blocked work it frees (set A's `top-unblock`);
   3. owner goal order (set A's `goals` query);
   4. inside a goal, unblockers first (`what-if` count);
   5. tie-break: `created`, then id.
   One slot per pull goes to the oldest goal-less item (ds-3in4yb5thk D6).
3. Also return the facts the reminders need, without raising anything: `p0_over_flow_blockers` (a P0 pulled while a flow-blocker waits, naming both), and `order_fights_graph` (an owner goal order that puts an item before something it depends on).
4. Filter out items whose ceiling forbids the stage being pulled for. The caller passes the stage (Plan for preparation, Execute for admission).
5. Tests in `tests/pull_order.rs` (the owning proof): a P0 with its dependencies inherited first; a flow-blocker for a running plan's item and one for an open incident, both ahead of goal items, ordered by work freed; then goal order and unblockers; a new item recorded with `dependsOn`/blocks links is placed at the next call with no other change; both reminder facts; the goal-less slot.

## Verify
`cargo test -p fgos-supervision pull_order` passes.

## Rollback
`git revert` the phase commit.

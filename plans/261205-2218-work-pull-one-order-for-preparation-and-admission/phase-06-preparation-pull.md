# Phase 6: Preparation pull, goal-list question and reminders

Hold (written as a hold, not a park: a parked phase blocks admission, backlog p-qo6dsjzbfu): do not start until `261205-1429-workflow-chaining-by-declared-artifacts` is `done`. Starts preparation heads through set B's seam (keeper starts from `workflow-cases` records, set B phase 7).

Status: parked. Capability: code:implement. Decisions: D16, D18, D19 (remind, intervene), D21; ds-3in4yb5thk D5, D7; criteria 2, 7, 13.

## Inputs
- Phase 5 on main; set B on main: the keeper path that starts a head for a `workflow-cases` record whose `needs.kind` is `role` (`shaper`, `planner`), and how that record carries the item id and ceiling.
- `packages/supervision/rust/src/wake.rs` (admission first, then the keeper); the capacity read `ports.admission.capacity()` (with p-kvqp2ih4mf's floors if landed).
- The questions crate / `fgos questions ask` input shape, and how an open question on a ref is found.

## Footprint
`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/src/pull_notice.rs` (new), `packages/supervision/rust/src/lib.rs`, `packages/supervision/rust/tests/wake.rs`, `changelog.d/261205-2218-preparation-pull.md`.

## Steps
1. Preparation pull (D16): on each wake, after admission, take the seam's preparation records and order them with `pull_order` at stage Plan. Drop items whose ceiling is below Plan and items that already have a `ready` or running plan. Start heads in that order while the same capacity read still has room after this wake's admission reservations. Each preparation start reserves room the same way a lead does. There is no separate preparation cap (D13, D16). The run receives the item's ceiling (ds-3in4yb5thk D7) through the seam's record.
2. Jump report (D19 intervene): each start whose `why` is `p0`, `p0-dependency` or `flow-blocker` is written to the wake's telemetry span and the supervision queue as decided-and-reported. Nothing is asked.
3. `pull_notice.rs` (D18, D19 remind) raises at most one open owner question per condition, keyed by a stable ref (for example `pull:goal-list:drained`, `pull:p0-over-flow-blocker:<item>`, `pull:order-fights-graph:<item>`, `pull:flow-blocker-waiting:<item>`), and skips a ref that already has an open question. The conditions:
   - active goals below N, the goal list's `reviewed` date expired, or the list drained (ds-3in4yb5thk D5, values from set A's goal query);
   - a P0 pulled while a flow-blocker waits;
   - the owner's order fights the graph;
   - a flow-blocker unpulled across two wakes.
   Each question uses the five-part form with a stated default. It never edits the goal list, and the pull keeps going on the goal-less slot.
4. Changelog fragment: the supervisor now prepares committed items in pull order and raises goal-list and order reminders.
5. Tests in `tests/wake.rs`:
   - an item with no ceiling is never prepared;
   - committed items are prepared in pull order;
   - admission is served before preparation in one wake;
   - no room means nothing is prepared;
   - a drained goal list raises exactly one question across two wakes;
   - each D19 reminder is raised once and deduplicated.

## Verify
`cargo test -p fgos-supervision wake` passes.

## Rollback
`git revert` the phase commit. Questions it raised stay in the store and can be cancelled with `fgos questions`.

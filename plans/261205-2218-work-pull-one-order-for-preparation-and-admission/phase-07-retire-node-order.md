# Phase 7: Retire the Node order modules

Hold (written as a hold, not a park: a parked phase blocks admission, backlog p-qo6dsjzbfu): do not start until `261205-1429-workflow-chaining-by-declared-artifacts` is `done`. The last callers (`src/intake/plan.mjs`, `src/intake/discovery.mjs`, Work's pools, `src/state/store.mjs` frontier use) go with set B's cut 2 and set A's phase 10.

Status: parked. Capability: code:implement. Decisions: ds-3in4yb5thk D26 (b), (c) (set C's share of the retirements); criterion 8.

## Inputs
- Main after set A and set B: run `rg -n "frontier.mjs|priority-formula|rankImpact|compareReadyOrder" src bin scripts test` to list the callers that remain.
- `src/state/frontier.mjs`, `src/state/priority-formula.mjs`, `src/state/impact.mjs`, `src/state/graph-harness.mjs`; tests `test/state/frontier.test.mjs`, `priority-formula.test.mjs`, `impact.test.mjs`, `graph-harness.test.mjs`.

## Footprint
`src/state/frontier.mjs`, `src/state/priority-formula.mjs`, `src/state/impact.mjs`, `src/state/graph-harness.mjs`, `src/state/store.mjs`, `src/intake/plan.mjs`, `src/intake/discovery.mjs`, `test/state/**`, `test/intake/**`, `test/node-files-baseline.txt`, `changelog.d/261205-2218-retire-node-priority-and-frontier-order.md`.

## Steps
1. For each remaining caller, delete the use when its module is already being retired, or move it to set A's Rust query (readiness) or to `pull_order` (order). Never port the key chain to Node.
2. Delete `frontier.mjs` (`compareReadyOrder` and readiness, if set A's `ready` query now owns readiness), `priority-formula.mjs`, and `rankImpact` (plus `impact.mjs` if nothing else is left in it).
3. Retire their tests. The phase report (in the commit body) names, for each one, the Rust test that now owns the behaviour (`tests/pull_order.rs`, set A's query tests) or says the behaviour was removed.
4. Update `test/node-files-baseline.txt` and write the changelog fragment.

## Verify
`npm test` passes; `ls src/state/frontier.mjs src/state/priority-formula.mjs` fails; `rg -n "rankImpact" src bin scripts` is empty.

## Rollback
`git revert` the phase commit.

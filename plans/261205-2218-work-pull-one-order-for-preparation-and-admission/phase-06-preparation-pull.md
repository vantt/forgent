# Phase 6: Preparation pull, goal-list question and reminders

Status: ready (re-plan 2026-12-17: set B is done). Capability: code:implement. Decisions: D16, D18, D19 (remind,
intervene), D21; ds-3in4yb5thk D5, D7; criteria 2, 7, 13.

## Inputs
- Phase 5. Set B on main: `apps/fgos/src/wiring/supervision.rs` `seam_items` (feeds ready plans and settled
  discussions), `keeper_workflow_cases`, the route table `domains/coding/registry.yaml` `workflowFor`
  (`item:init` -> discover, `discussion:open` -> shape, `discussion:settled` -> plan), `keeper::decide` (record order
  under `caps.starts`, read after admission).

## Footprint
`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/src/pull_notice.rs` (new),
`packages/supervision/rust/src/lib.rs`, `packages/supervision/rust/tests/wake.rs`,
`apps/fgos/src/wiring/supervision.rs`, `core/config-standard/supervisor.yaml`,
`core/config-schema/supervisor.schema.yaml`, `changelog.d/261205-2218-preparation-pull.md`.

## Steps
1. Preparation pull (D16): `seam_items` feeds the seam in `pull_order` at stage `plan`: every pulled item with no
   `ready` or running plan, as its latest artifact (a settled or open discussion that names it, else the bare item at
   `item:init`); a settled discussion whose items do not reach `plan` is no longer fed. Ready plans stay fed first (the
   lead waits on admission). The keeper starts in that order while `caps.starts` has room.
2. Jumps (D19 intervene): an admission or a fed item whose `why` is `p0`, `p0-dependency` or `flow-blocker` raises one
   `pull-jump` queue event, closed by the watcher itself.
3. `pull_notice.rs` (D18, D19 remind): pure conditions to `owner-notice` events with a stable id per condition and
   ref (`work:goal-list#pull-goal-list`, `work:<item>#pull-p0-over-flow-blocker`,
   `work:<item>#pull-order-fights-graph`, `work:<item>#pull-flow-blocker-waiting`), raised once through the queue.
   Goal list: active goals below `supervisor.goalListMinActive`, a `reviewed` date older than
   `supervisor.goalListReviewDays`, or no active goal with an open item.
4. Changelog fragment; tests in `tests/wake.rs` and the wiring's seam tests.

## Verify
`cargo test -p fgos-supervision wake` and `cargo test -p fgos seam` pass.

## Rollback
`git revert` the phase commit. Raised notices stay in the queue and are closed by the supervisor.

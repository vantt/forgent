# Phase 8: Machines start only their own list

Capability: `code:implement`. Decisions: D6 as changed by D14, D9, D14, D17. Criteria 4, 5, 13, 15, 23.

## Inputs
- `admit_ready`, `ready_plan_hold` (`packages/supervision/rust/src/wake.rs`); `pull_order.rs`; `placement`, `admission_hold`,
  `takes_a_lead` (`portfolio.rs`); `KeeperSnapshot::collect`, `KeeperPlayers::start_hold`, `run_keep` (`wiring/supervision.rs`);
  `standing_order_source.rs`; the sweep in `watcher.rs`.

## Files
`packages/supervision/rust/**`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/{supervision,allocator}/**`,
`apps/fgos/src/wiring/item_discovery.rs`, `apps/fgos/src/wiring/head_session/start.rs`,
`apps/fgos/tests/{supervision_verbs,allocator_two_machines}.rs`, `core/watcher/**`.

## Steps
1. Call the allocator's run in each keeper run, before admission.
2. Let admission take plans from this machine's list only, top first, and keep what it must judge at the moment of the start:
   machine id, seat, floors, role collision, claim. Do the same for the keeper's discovery, shaper and planner starts.
3. Delete what the core now owns: `admission_order`, `admissible`, `preparation`'s own order, the host and preference holds of
   `admission_hold`, the hint rule of the sweep, `PLAN_CAP`. Move every caller in this change and their tests to the core's.
4. Standing orders: the source keeps naming its current step and raising one with no input, and starts nothing.
5. Write `running` when the claim is won, `done` or `failed` with its reason at the end, on every path: keeper start, hand
   start, fast lane, rotation, takeover (the old entry `failed: machine-lost`, a new one opened). A hand start needs no list entry.
6. Give the reasons their words: no seat holder, list older than the takeover time, store behind, origin unreachable. A machine
   whose seat holder is silent goes on with the list it has.
7. Check the start path of a machine on the previous release beside a new one: the claim alone decides, as today.

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos --test allocator_two_machines`,
then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: both machines given the same facts compute the same list;
an item added by a bare `backlog add` is started with no other call; `git grep` finds none of the deleted names.

## Rollback
Revert this phase and phases 9 to 12 together; the earlier ones may stay.

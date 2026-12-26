# Phase 9: Machines start only their own list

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
1. Let admission take plans from this machine's list only, top first, and keep what it must judge at the moment of the start:
   machine id, seat, floors, role collision, claim. Do the same for the keeper's discovery, shaper and planner starts.
2. While a fresh machine publishes no rooms it runs an older release, which claims neither discovery nor shaping. Until every fresh
   machine publishes them, assign neither phase; the board says why, and the older machine goes on by itself.
3. Delete what the core now owns: the functions `admission_order`, `admissible` and `preparation`, the host and preference holds of
   `admission_hold`, the hint rule of the sweep. Move every caller in this change: `supervisor::plans` judges admissible from the
   list, and `seam_items` (also read by `fgos workflow records`) takes its items from the core's candidates.
4. Move `PLAN_CAP` into the core's limits with its number and its count unchanged.
5. Keep the reports that depended on the deleted code: a jump ahead of the goal order and a jump waiting for room are raised from the
   core's decision. Their owning tests in `wake.rs` move with them.
6. Standing orders: the source keeps naming its current step and raising one with no input, and starts nothing.
7. `supervisor fast-lane` is a start by hand on this machine: it keeps the lead slot with its reserve, the seat, the floors and the
   collision check, and needs no list entry.
8. Give the reasons their words: no seat holder, list older than the takeover time, store behind, origin unreachable. A machine
   whose seat holder is silent goes on with the list it has.

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos --test allocator_two_machines`,
then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: both machines given the same facts compute the same list;
an item added by any caller and then triaged is started with no step that names a machine; `git grep` finds no definition or
call of the deleted functions; with an older machine beside a new one no discovery is assigned.

## Rollback
Revert this phase and phases 10 to 14 together; the earlier ones may stay.

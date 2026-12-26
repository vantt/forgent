# Phase 9: Pause, resume and the wait verb

Capability: `code:implement`. Decisions: D12, D13, D16, D17. Criteria 16, 17, 18.

## Inputs
- `lead_load`, `capped_lead_load`, `lead_slot_free` (`supervisor.rs`) and the test
  `a_running_plan_waiting_on_an_owner_question_still_holds_its_slot`; the sleep rule (`sleep_orders`, `run_sleeps` in `keeper.rs`,
  `KeeperSleepers` in `wiring/supervision.rs`); a wake after a sleep (`head_session/start.rs`).

## Files
`packages/supervision/rust/**`, `apps/fgos/src/wiring/**`, `apps/fgos/src/{routing,cli_projector}.rs`,
`apps/fgos/tests/supervision_verbs.rs`, the command manifest and routes, the head permission table and its test,
`packages/run-supervisor/contracts/head-request-refusals.v1.json`, `test/rust-host/**`.

## Steps
1. Add `fgos supervisor wait <item> --for <item> --until main|released` and `--end`. A head may write a wait only for the item its
   own role is bound to; the supervisor for any. A cycle is accepted and raised, not refused: refusing would hide it.
2. Carry a pause out with the sleep that exists: mail the head to reach a safe point, save and stop; when it is idle with no
   running ticket, put it to sleep; then write `paused`. A head that does not stop stays `running`, and the board says so.
3. Carry a resume out with the wake that exists, ahead of any unstarted start; then write `running`.
4. A paused plan holds no `maxLeads` slot; a plan that waits without having given up its room still does. Change the owning
   tests with the rule and say in the commit which behaviour each now proves.
5. Close a wait when any machine sees its condition met. Closing twice is harmless.
6. Cover a machine that restarts between pause and resume, and one that dies while an item is paused (the claim is swept as usual).

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos-session-host`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: with one slot, A waiting for B sleeps, B runs to its end, A wakes with
its session; a head asking to write a wait for another item is refused.

## Rollback
Revert; wake paused heads with `fgos session start`.

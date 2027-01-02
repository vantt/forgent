# Phase 10: Pause, resume and the wait verb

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
2. The sleep that exists never reaches a lead, because its record never waits, and its `wakeAt` would bring it back too early, past
   the slot count. So let the plans source read the ledger: a paused entry, or one told to pause, waits with no time limit until
   it is told to resume, and a lead's start asks for its slot again when it comes back from a pause.
3. Pause: mail the head once per directive to reach a safe point, save and stop; when it is idle with no running ticket, put it to
   sleep; then write `paused`. A head that does not stop stays `running`, and the board says so.
4. A wait that ends before the head sleeps cancels the directive and sends one mail to go on. Otherwise resume with the wake that
   exists, ahead of any unstarted start, then write `running`.
5. A paused plan holds no `maxLeads` slot, nor does one queued behind another at a heavy step; a plan that waits without having given
   up its room still does. Change the owning tests with the rule and say in the commit which behaviour each now proves.
6. The machine that holds the waiting item closes its wait when it sees the condition met. Closing twice is harmless.
7. A discovery is one short run with no session to talk to: it finishes, and no pause is written for it.
8. Cover a machine that restarts between pause and resume, and one that dies while an item is paused (the claim is swept as usual).

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos-session-host`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: with one slot, A waiting for B sleeps, B runs to its end, A wakes with
its session; a head asking to write a wait for another item is refused.

## Rollback
Revert; wake paused heads with `fgos session start`.

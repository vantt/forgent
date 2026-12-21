# Phase 06: Watcher detects only; keeper job

Discussion D1, D2, §6 placement table; task §7.3, §7.4. Criteria 3, 4 (watcher actions and takeover).

## Inputs

- `packages/supervision/rust/src/watcher.rs` (`Ports`, `tick`, `run_action`, `wake`, `claim_sweep`, `ClaimWatch`).
- `packages/supervision/rust/src/keeper.rs` (`decide`, `Ports`, `Raise`), `packages/supervision/rust/src/wake.rs`
  (`run_keeper`, `wake`).
- `apps/fgos/src/wiring/supervision.rs` (`run_tick`, `HostClaimWatch`, `WakeInProcess`, `MailboxNotifier`,
  `HostReview`, `act_on_lead_turn_ended`, `raise_tending_failure`).
- `apps/fgos/src/wiring/presence.rs` (`heartbeat_if_due`), `apps/fgos/src/wiring/mailbox_sync.rs:71-74`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `watcher::tick`, `watcher::Ports`, `ClaimWatch`, `run_tick`, `heartbeat_if_due`.
2. Watcher: remove `wake`, `review` start, `notifier`, `stop_stuck` and `ClaimWatch::{heartbeat, take_over}` from
   `watcher::Ports`; `tick` raises every row (including `claim-holder-stale`, the stale-holder finding) and keeps only
   its tick state, its pace and the questions view refresh. The `review-due` row and the stuck row stay detections.
3. Keeper job: `fgos keeper run [--dir]` (verb in the command manifest and catalog), under its own lock. It reads the
   open events and runs one rule per event kind, by the existing `watcher.actions` / `watcher.defaultAction` map:
   wake the supervisor (the wake door), start a review, notify, stop a stuck head, take a stale claim over (the claim
   door, same reason text and refusal handling as `HostClaimWatch::take_over` today). A rule's failure raises one
   keeper event (reuse `raise_tending_failure`) and the next rule runs.
4. Presence job: `fgos identity presence --publish` calls `heartbeat_if_due` once; delete the call in
   `mailbox_sync.rs` and in the tick. The scheduler job table row `presence` (phase 01) runs it every pulse.
5. `run_tick` keeps only the detect ports; `act_on_lead_turn_ended` becomes the keeper's wake rule for
   `lead-turn-ended`.
6. Tests: `packages/supervision/rust/tests/watcher.rs` asserts the tick calls no acting port (the ports type has
   none) and raises stale holders; `packages/supervision/rust/tests/keeper.rs` owns each moved action and the
   "failed rule raises one event, next rule runs" behaviour; retire the watcher tests whose behaviour moved, naming
   the keeper test that now owns it in the commit body.

## Verify

`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs --test mailbox_sync_child` and
`fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit; the old tick acts again.

## Landing notes (2026-12-21)

- Delivered: steps 1-3, 5 and 6. `fgos keeper run` rides the existing `watcher.tick` operation (route `keeper`, `mutates_store: true`).
  The keeper's rules live in `packages/supervision/rust/src/keep.rs`; `event_id` moved to `queue.rs`, `HeldClaim` to `portfolio.rs`,
  and the mailbox adapter to the host (`notify.rs` is gone), so `fgos coding authority check --diff` shows no new edge.
- The head, ticket, disk and question-default tending the tick rode now runs at the start of each `keeper run` (`tend_on_keep` in
  `supervision.rs`); phase 07 turns those steps into keeper rules and deletes that function. `run_wake` still tends; phase 07 owns it.
- Step 4 (presence job) is not delivered here: the scheduler row names `fgos presence heartbeat`, which no phase of this unit has
  created yet, so the call in `mailbox_sync.rs` stays until that verb exists; the tick no longer publishes presence. Delete the
  `mailbox_sync.rs` call in the change that adds the verb (criterion 3, second half).
- `apps/fgos/tests/mailbox_sync_child.rs` does not exist; nothing to move there.
- The `watcher.actions` / `watcher.defaultAction` description wording is unchanged: the committed config copies those doc lines and
  the config check reads the installed standard, so a wording change waits for a release.

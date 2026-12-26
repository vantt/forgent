# Phase 8: The allocator runs, and running work is on the ledger

Capability: `code:implement`. Decisions: D13, D14, D16, D17, D22. Criteria 21, 22, 26, 27.

## Inputs
- The adapters of phase 7, the seat of phase 2, `run_keep` (`apps/fgos/src/wiring/supervision.rs`), `conduct`
  (`item_discovery.rs`), `place_head` (`head_session/start.rs`), `run_fast_lane`.

## Files
`packages/supervision/rust/**`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/allocator/**`,
`apps/fgos/src/wiring/{allocator_seat,backlog_door,item_discovery,head_claim}.rs`, `apps/fgos/src/wiring/head_session/**`,
`apps/fgos/tests/{supervision_verbs,allocator_two_machines,allocator_projects}.rs`.

## Steps
1. In each keeper run, before admission: refresh the seat; with it, take a snapshot, decide, append under the seat's epoch, and only
   then renew the seat's time. Starts still follow the old path until phase 9, so what is decided here is only recorded.
2. Store the snapshot by digest under `.fgos/runtime/allocator/snapshots/`, only when something was decided, within `snapshotKeepMb`.
3. Write `running` when a claim is won, `done` or `failed` with its reason at the end, on every path: keeper start, hand start, fast
   lane, rotation, wake, takeover (the old entry `failed: machine-lost`, a new one opened).
4. Each keeper run adopts what it holds: a live claim of this machine with no entry gets one, marked adopted. This covers work
   running at the first start of the release, and a process that died between its claim and its entry.
5. Activities of an open case (`fgos run --case`) belong to the entry of the phase that opened the case and get none of their own.
6. A history that cannot be read whole gives no decision and no renewal, so another machine takes the seat.

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test allocator_two_machines`, `cargo test -p fgos --test allocator_projects`,
then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: every start path leaves exactly one open entry and closes it;
two projects on two machines, each seat on another one, write nothing into each other; a live holder that fails loses the seat.

## Rollback
Revert. The events stay and nothing reads them.

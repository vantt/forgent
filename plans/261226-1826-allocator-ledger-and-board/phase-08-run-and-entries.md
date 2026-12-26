# Phase 8: The allocator runs, and running work is on the ledger

Capability: `code:implement`. Decisions: D13, D14, D16, D17, D22. Criteria 21, 22, 26, 27.

## Inputs
- **Starts after land point 3 of `261226-1756-store-fast-front`**: callers then open a ledger through one door and write with one
  conditional write. Read its phases 9 and 11 and `packages/store/rust/open`.
- The adapters of phase 7, the seat of phase 2, `run_keep` (`apps/fgos/src/wiring/supervision.rs`), `conduct`
  (`item_discovery.rs`), `place_head` (`head_session/start.rs`), `run_fast_lane`.

## Files
`packages/supervision/rust/**`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/allocator/**`,
`packages/supervision/contracts/event-streams.v1.json`, `apps/fgos/src/wiring/{allocator_seat,backlog_door,item_discovery,head_claim}.rs`, `apps/fgos/src/wiring/head_session/**`,
`apps/fgos/tests/{supervision_verbs,allocator_two_machines,allocator_projects}.rs`.

## Steps
1. Write the ledger adapter on that door: declare `project:allocation` in this component's contract (`peers`, `mergeable`, 7 days once it
   leaves git, git as its durable place until then), hand the phase 1 fold in as its rule, append with the conditional write. An
   unchanged decision appends nothing. Measure one whole snapshot on this repository's real data on the host and record it in
   `reports/`; above 15 s, find the slow read before going on.
2. In each keeper run, before admission: refresh the seat; with it, take a snapshot, decide, append under the seat's epoch, and only
   then renew the seat's time. Starts still follow the old path until phase 9, so what is decided here is only recorded.
3. Store the snapshot by digest under `.fgos/runtime/allocator/snapshots/`, only when something was decided, within `snapshotKeepMb`.
4. Write `running` when a claim is won, `done` or `failed` with its reason at the end, on every path: keeper start, hand start, fast
   lane, rotation, wake, takeover (the old entry `failed: machine-lost`, a new one opened).
5. Each keeper run adopts what it holds: a live claim of this machine with no entry gets one, marked adopted. This covers work
   running at the first start of the release, and a process that died between its claim and its entry.
6. Activities of an open case (`fgos run --case`) belong to the entry of the phase that opened the case and get none of their own.
7. A history that cannot be read whole gives no decision and no renewal, so another machine takes the seat.

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test allocator_two_machines`, `cargo test -p fgos --test allocator_projects`,
then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: every start path leaves exactly one open entry and closes it;
two projects on two machines, each seat on another one, write nothing into each other; a live holder that fails loses the seat.

## Rollback
Revert. The events stay and nothing reads them.

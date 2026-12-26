# Phase 7: Seven adapters and the allocator's run

Capability: `code:implement`. Decisions: D9, D14, D18, D21, D22. Criteria 21, 22, 24, 26, 32.

## Inputs
- The ports of phase 1; `work_facts`, `preparation_pull`, `seam_items`, `domain_routes`, `measured_seats`, `free_leads`
  (`apps/fgos/src/wiring/supervision.rs`); `wiring/presence.rs`; `docs/platform/fgosd/spec.md` section 5;
  `read_fresh_waiting` (`packages/run-supervisor/rust/src/head_request.rs`).

## Files
`apps/fgos/src/wiring/allocator/**`, `apps/fgos/src/wiring/{allocator_seat,mod,presence}.rs`,
`packages/identity/rust/src/presence.rs` and `tests/{presence,live}.rs`,
`packages/run-supervisor/rust/{src,tests}/head_request.rs`, `apps/fgos/Cargo.toml`,
`apps/fgos/tests/{allocator_projects,allocator_two_machines}.rs`.

## Steps
1. One adapter file per port. Items and phases build on the functions above, for every domain that has a route table, not only
   coding. The value order is `owner_lens`; no other order is computed.
2. Rooms: publish in the presence record, beside `freeLeads`, a room per kind (lead, planner, worker, session). A machine on an
   older release has only `freeLeads` and gets nothing but plans.
3. Person: count, over every project listed with `fgosd` on this machine, its open `during` entries and waiting results through
   the questions door and the ledger, opened for reading only. A project that cannot be read is named in the snapshot.
4. Conditions: `on-main` is the item `done` in the record; `released` is its delivery commit an ancestor of the active
   release's `sourceRevision`. Heavy steps: make the gate's waiting markers readable; read the land's merge slot holder.
5. Ledger: append and read through `fgos_event_store::clone` only, with `append_after_read`. An unchanged decision appends nothing.
6. The run: refresh the seat; without it, stop. With it: snapshot, decide, append under the seat's epoch. Store the snapshot by
   digest under `.fgos/runtime/allocator/snapshots/`, only when something was decided, within `snapshotKeepMb`.
7. Keep the run callable but not called by the keeper until phase 8. Measure one run on this repository's real data; record it in `reports/`.

## Verify
`cargo test -p fgos --test allocator_projects`, `cargo test -p fgos --test allocator_two_machines`,
`cargo test -p fgos-identity`, then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: two projects on two machines,
the seat of each on another one, and neither store holds an event of the other; an old reader accepts the new
presence record; one run on real data (about 700 open items) takes under 5 s.

## Rollback
Revert. The extra presence fields disappear with the next heartbeat.

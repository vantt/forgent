# Phase 7: The adapters that need no store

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
2. Rooms: publish in the presence record, beside `freeLeads`, a room per kind (lead, fast-lane lead, planner, worker, session).
3. Person: ask each other project listed with `fgosd` on this machine through that project's own activated `fgos` (its questions, and its
   count of `during` entries), read-only and bounded in time. Never open its store: it may run another release. A
   project that does not answer is named in the snapshot.
4. Conditions, judged on the machine that holds the waiting item: `on-main` is the awaited item `done` in the record. `released` is
   that machine's active release containing the merge the awaited plan landed with (land's own record of the branch), by ancestry
   of `sourceRevision`. In a project whose code is not the release's source, or with no `sourceRevision`, `released` cannot be
   measured and is refused when the wait is written.
5. Heavy steps: make the gate's waiting markers readable; read the land's merge slot holder.
6. Nothing here opens the event store. What these adapters need from it comes through doors that exist (the item door, the
   questions door, `fgos` of another project), so the Store plan's cutover has nothing to move here. The ledger's adapter is phase 8.

## Verify
`cargo test -p fgos --test allocator_projects`, `cargo test -p fgos --test allocator_two_machines`,
`cargo test -p fgos-identity`, then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: reading two projects leaves the other one's store untouched; an old reader accepts the new
presence record; `git grep` finds no use of the store in the six files.

## Rollback
Revert. The extra presence fields disappear with the next heartbeat.

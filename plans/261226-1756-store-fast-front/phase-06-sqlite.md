# Phase 6: SQLite adapter

Capability: `code:implement`. Decisions: §6.2, criteria 1, 4, 15, 16.

## Inputs
- `reports/measure/results.md`; the local-storage port and its test suite from phase 3; discussion §6.2.
- `packages/store/rust/store/tests/{kill_append,append_recovery,read_only_state_root}.rs`: behaviours that must survive.

## Files
`packages/store/rust/sqlite/**`.

## Steps
1. Create the schema: events as rows with the envelope as columns and the payload as the original bytes; state rows with
   the declared fields as indexed columns; per state its rule version and the numbers it covers; floors; metadata with the
   schema version and the conversion time.
2. Write events and state in one transaction, WAL with `synchronous=FULL`, one connection per open.
3. Take the store's short lock before `BEGIN IMMEDIATE`, because SQLite does not queue fairly.
4. Detect kept state that is damaged, missing, half written or of another rule version, and report it so that the caller
   rebuilds. A damaged event table is an error that names the durable places and machines it can be refilled from, never an
   empty store.
5. Open for reading on a read-only mount in the way phase 1 proved.
6. Keep every SQL string in this crate.

## Verify
`cargo test -p fgos-store-sqlite`. Pass: the port's suite, `tests/kill.rs` (kill at random points; every acknowledged event is
there, no half group), `tests/eight_writers.rs` (1,200 events, no wait over 1 s on an idle machine), damaged-state tests.

## Rollback
Delete the crate's content; nothing opens it before phase 9.

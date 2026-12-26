# Phase 9: One door: opening, conditional write, conversion

Capability: `code:implement`. Decisions: Y1, Y2, §6.2, §6.8, §6.11, criteria 2, 10, 16, 18.

## Inputs
- Discussion §6.8, §6.11, Y1-Y3; the crates of phases 3, 6 and 7; `apps/fgos/src/wiring/identity_log.rs` (`StoreLog`);
  `packages/store/rust/store/src/{clone,identity,append,locks}.rs`; `domains/coding/rust/src/authority/score.rs` (gives up after
  eight stale appends).

## Files
`packages/store/rust/store/**`, new modules beside the old ones; callers move in phase 10.

## Steps
1. Open a ledger by directory and name; the store finds its files, lock, durable place and link by itself. A clone that
   never wrote still opens and reads as empty.
2. Offer: append; read from a number; take kept state (whole, by key, by declared field); and read-then-write with a
   condition: the caller gives the number it read to and a check; under the short lock the store hands it only the newer
   events, runs the check again and writes, or answers that the condition changed. There is no retry loop.
3. Fold inside the write or when foreign events arrive, never in a read. An `ordered` ledger that receives an event sorting
   before folded ones refolds from zero, unless phase 1 showed a full refold above 1 s; then keep save points and say so.
4. Convert a clone once, under `event-seal` then `event-append`: copy every event into a new SQLite file, compare counts,
   numbers and hashes, then write `store.json` with `v: 2`, then use it. An older binary refuses `v: 2`, so it cannot write to
   the old files afterwards. Killed at any step, the next open continues or starts again; the old files are untouched.
5. Export new events back to the old open-log layout (`fgos events export --format open-log`) and return `store.json` to `v: 1`.
6. Delete the old files 30 days after conversion, only if they still match the kept events by count and hash.
7. Keep the read limit and the reader's way of naming skipped machines: a missing or rewound copy of another machine warns
   and never refuses the read (`p-kwhf2xc2mi`).
8. Write the examples `read-cost` and `split-parity`.

## Verify
`cargo test -p fgos-store`. Pass: `tests/{kept_state,conditional_write}.rs`; conversion killed at every step; an old binary's
append refused after conversion; convert, export and compare byte for byte on the scratch copy of real data.

## Rollback
Revert; no clone converts before phase 10 lands.

# Phase 9: One door: opening, folds, conditional write

Capability: `code:implement`. Decisions: Y1, Y2, §6.2, §6.8, §6.11, criteria 2, 10, 16, 18.

## Inputs
- Discussion §6.8, §6.11, Y1-Y3; the crates of phases 3, 6 and 7; `apps/fgos/src/wiring/identity_log.rs` (`StoreLog`);
  `packages/store/rust/store/src/{clone,identity,append,locks}.rs`; `domains/coding/rust/src/authority/score.rs` (gives up after
  eight stale appends).

## Files
`packages/store/rust/open/**`, new modules beside the old ones; callers move in phase 10.

## Steps
The crate is `store-open`: it wires and converts. A rule that lands here by habit belongs to `core`.

1. Give the door in two halves: the ledger port in `core`, which every component uses, and the opening in `store`, which only a
   program's entry calls. Open a ledger by directory and name; the store finds its files, lock, durable place and link by itself. A clone that
   never wrote still opens and reads as empty.
2. Offer: append; read from a number; take kept state (whole, by key, by declared field); and read-then-write with a
   condition: the caller gives the number it read to and a check; under the short lock the store hands it only the newer
   events, runs the check again and writes, or answers that the condition changed. There is no retry loop.
3. Fold inside the write or when foreign events arrive, never in a read. An `ordered` ledger that receives an event sorting
   before folded ones refolds from zero, unless phase 1 showed a full refold of that ledger above 1 s; then keep save points for it and
   say so. `project` is the largest and carries several folds until phases 13 and 15, so its number decides for the cutover.
4. A database that is missing or was rebuilt mints a new clone id before its first write: numbers acknowledged after the last
   push may exist elsewhere and must not be given out twice.
   `v: 2` without a database refuses reads until it is refilled; it never reads as empty.
5. Recheck `store.json` under the short lock on every write, so a process that opened before a conversion or a way back
   cannot write to a store that is no longer in use.
6. Keep the read limit and the reader's way of naming skipped machines: a missing or rewound copy of another machine warns
   and never refuses the read (`p-kwhf2xc2mi`).
7. Write the example `read-cost`.

## Verify
`cargo test -p fgos-store-open`. Pass: `tests/{kept_state,conditional_write}.rs`; a write refused after `store.json` changed under it;
a missing database gives a new clone id and no repeated number.

## Rollback
Revert; nothing calls the new door before phase 10.

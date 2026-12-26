# Phase 7: Git adapter and the legacy door

Capability: `code:implement`. Decisions: D4, §6.4, §6.7 (durable port), X3, R1, R8, N4.

## Inputs
- Discussion §6.4, §6.7 "Cửa ghi bền", findings R1, R7, R8, N4; `docs/platform/store/spec.md` sections 10, 11, 14.
- `packages/store/rust/store/src/{seal,publish,receipt,refs,walk,reconcile,refspec,sync,commit_memo,legacy,legacy_import,fence}.rs`
  and their tests.

## Files
`packages/store/rust/git/**`. The old modules stay where they are until phase 10 deletes them, so trunk keeps working; this
phase copies nothing that it does not move whole, and phase 10 removes the originals in the same land point.

## Steps
1. Implement the durable port on `refs/fgos/events/*`. Commit kinds, trees and messages stay byte for byte as they are.
2. Take a batch covering several ledgers as one commit per ledger and one push.
3. Read back events from a number, so a clone whose SQLite file is gone rebuilds every git ledger.
4. Allow carrying for an absent clone: append its events after the tip of its branch on origin, only when they continue it;
   let that clone take them back when the hashes match its own. Loosen the current checks for exactly this case.
5. Refuse to push an event whose predecessor origin lacks, and name the predecessor; the caller sends it first or along.
6. Put legacy history (`refs/fgos/legacy`, old file layout) behind one separate door that only a reader who asks uses.
7. Never hold a store lock during a fetch or push.

## Verify
`cargo test -p fgos-store-git`. Pass: the durable port's suite; a commit made by the old code is read, and one made here is
read by the old reader (fixtures from both sides); three clones on a bare origin; a carried event returns to its owner once.

## Rollback
Delete the crate's content; nothing uses it before phase 9.

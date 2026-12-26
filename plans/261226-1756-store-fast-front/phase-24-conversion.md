# Phase 24: Conversion and the way back

Capability: `code:implement`. Decisions: §6.8, criteria 10 and 16. Runs between phases 9 and 10.

## Inputs
- Discussion §6.8; the door of phase 9; `packages/store/rust/store/src/{identity,append,receipt,rotate,seal,walk}.rs` (what an old
  binary accepts: `known_receipt_tip`, `own_origin_bounded`); the chain function of phase 4; the conversion time of phase 1.

## Files
`packages/store/rust/open/**`.

## Steps
1. Convert a clone once, by an explicit operation, never inside an open or a read. The store lives in the git common directory,
   which every linked worktree shares, so only the host of the clone's **activated** release may convert; any other host, a
   development build above all, refuses with `store-not-converted` and changes nothing. Under `event-seal` then
   `event-append`: copy every event into a new SQLite file, compare counts, numbers and hashes, then write `store.json` with
   `v: 2`; the store is in use from that write on. An older binary refuses `v: 2`. Killed before that write, the next run
   starts again and the old files are the truth; killed after it, conversion is complete.
   Copy without the locks first, then take them only for what arrived since, so writers wait under 5 s.
2. Give the way back, `revert-conversion`. The git format never changed, so git is the carrier:
   a. write a hold marker that stops every new release from converting again until a person clears it;
   b. with no lock held, push every event this clone holds, its own and those of others that origin lacks;
   c. take `event-seal`, then `event-append`. Write this clone's own events that arrived since into the old open log, in order;
      if an event of another clone arrived since, let the locks go and repeat from b;
   d. rebuild `sealed.json` and `hwm.json` for the present tips, then set `v: 1`, under the same locks;
   e. let the locks go and run the chain function of phase 4, so claims, presence and mail bodies work for the old release.
   It refuses, naming them, while origin is unreachable or a ledger is off git. No lock is held during a push.
3. A position declared lost counts as held by origin once the declaration is pushed, so events that depend on it still reach
   git. The way back lists such ledgers and says that the previous release will refuse to read them.
4. Delete the old files 30 days after conversion, only if they still match the kept events by count and hash.
5. Write the example `split-parity`.

## Verify
`cargo test -p fgos-store-open`. Pass: killed at every step of both directions, the clone is in one of two whole states and running the
same command again finishes it; a writer that never pauses loses no acknowledged event in either direction; a linked worktree's
development host is refused; the previous release's real binary is refused after conversion and changes nothing (append, read,
sync, `doctor --fix`), and after the way back does all four plus a claim and a mail body, with a push, a carried commit and an
event that came only over the link in between; real data converted and exported compares byte for byte.

## Rollback
Revert; nothing calls the conversion before phase 10.

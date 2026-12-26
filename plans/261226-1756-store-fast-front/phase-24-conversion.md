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
   a. check first that origin answers and that no ledger is off git; else refuse and name what is missing. A marker left by a killed run is
      removed on that refusal, so the clone goes on as before;
   b. under `event-append`, write a hold marker beside `store.json`. It does two things: no new release converts this clone again, and
      the store **takes in no event of another clone**, from git or over the link. The door that writes foreign events reads the
      marker under the same lock, so nothing foreign arrives after this step. Own writes go on;
   c. with no lock held, push every event this clone holds, its own and those of others that origin lacks. Because the set of foreign
      events is now fixed, this ends;
   d. take `event-seal`, then `event-append`. Build the old open log aside, holding exactly this clone's own events that arrived since c,
      in order, and put it in place whole, so neither a second run nor what was there before conversion can double an event;
   e. rebuild `sealed.json` and `hwm.json` for the present tips, then set `v: 1`, under the same locks;
   f. let the locks go and run the chain function of phase 4, so claims, presence and mail bodies work for the old release.
   No lock is held during a push. If c fails, the marker is removed and the clone is as it was; killed, the marker stays, status says
   so, and the same command finishes or refuses. After `v: 1` only the ban on converting is left: an old release does not read the
   marker and fetches from git as it always did. What the other clones wrote meanwhile is still on their disks and reaches git from there.
3. A position declared lost counts as held by origin once the declaration is pushed, so events that depend on it still reach
   git. The way back lists such ledgers and says that the previous release will refuse to read them.
4. Give the function that deletes the old files 30 days after conversion, only if they still match the kept events by count and
   hash. Nothing calls it here; phase 20 step 7 does.
5. Write the example `split-parity`.

## Verify
`cargo test -p fgos-store-open`. Pass: killed at every step of both directions, the clone is in one of two whole states and running the
same command again finishes it; a writer that never pauses loses no acknowledged event in either direction; a linked worktree's
development host is refused; the way back ends while another clone keeps pushing events to origin, and refuses with nothing changed
when origin does not answer; the previous release's real binary is refused after conversion and changes nothing (append, read,
sync, `doctor --fix`), and after the way back does all four plus a claim and a mail body, with a push and a carried commit in
between; on a driven clock the deletion function keeps the files on day 29, deletes them on day 30, and keeps them when a hash differs;
real data converted and exported compares byte for byte.
Two cases are proven where their parts exist: an event that came only over the link in phase 18, a position declared lost in phase 21.

## Rollback
Revert; nothing calls the conversion before phase 10.

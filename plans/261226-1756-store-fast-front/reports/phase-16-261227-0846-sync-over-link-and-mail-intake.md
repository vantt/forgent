# Phase 16 (sync over the link) and phase 15 step 4 (mail takes what is new from the store)

Branch `store-fast-front/p16`, five commits `5649327201..18ad3aa5f0`. Not merged, pushed or landed.

## What was built

**Store core.** `receive` now goes through the rules of exchange, ledger by ledger, which fixes the floor bug (an event
at or below a floor was ignored). New: compare numbers, answer a request, take a floor, and per-consumer "not taken
yet" (`untaken`, `take`). A closed clone id is kept among the former ids, and the store record follows the new id.

**Link (`packages/store/rust/open/src/sync/`).** After a write is answered, its events go to the outbox outside the
lock. The receiver writes, then answers with the numbers on disk. Numbers and hashes are compared at link up and each
minute. A body over the item limit is cut into pieces and put together before anything is written. A clone is
reachable only for two minutes after an exchange of numbers. While the hold marker is there, nothing is taken and the
sender is told. Delay is measured on the sender.

**Bus.** It hands the store of each shared project `{kind: link, up: true}` at link up and each minute. The send window
already freed places at the deadline, so step 4 needed no change.

**Mail.** The `mailbox` consumer takes what the store holds and it has not taken. A gap holds nothing back. Events are
marked taken only after the record holds the outcome, so a dropped mail cannot go unsettled. Held mail is not marked;
it and the reason are listed in `remote-held.json`. Positions kept by an older release are honoured once.

## The known points

| Point | Finding |
|---|---|
| `receive` ignores events at or below a floor | True; fixed |
| Lost events must be asked for again | The minute pulse compares numbers again |
| `events` channel had no receiver | Added |
| Clone id file of the bus | Written only by a send that names a clone, and read again every 2 s. After a clone id closes it is stale until the next send |

## Proof

- `packages/store/rust/open/tests/sync.rs`: 10 tests, two or three scratch clones carried by hand through their real
  outboxes (lost, repeated, reordered, long event, held clone, restored disk, `slow_far_side`).
- One new bus decision test; one new mail test for the old positions; mail tests that read the cursor now read what
  has been taken. The 1,000-item window and lost-confirmation cases were already covered by the bus tests.
- `cargo test --workspace --no-fail-fast`: exit 0. `cargo fmt --all --check`: clean.
- `node scripts/run-tests.mjs`: 1475 tests, 1 failure under full load
  (`test/run-supervisor/direct-crash-matrix.test.mjs`, "a supervisor killed midway"). The file passes 5/5 alone. It was
  not run against the branch point.
- `fgos coding test run` and `verify` were not run, as instructed. No three-machine or live-bus run.

Two bus test fixtures changed: the stand-in now writes each delivered line in one write (two channels delivering at
once split each other's lines), and the program test leaves the link word out of the `events` items it counts.

## Limits left open

- One event that fails validation makes its whole delivery batch answer `not-ready`, including good events of other
  ledgers. This could repeat at each pulse.
- The coding domain binary opens the store with no link, so its writes travel at the next pulse (up to 60 s).
- A reaches C through B at the next pulse, not at once.
- `peers()` and the measured delays are not shown by any verb yet (phase 21).
- Rebuild does not add the old clone id to the former ids (phase 17).
- No ledger has a floor yet. Absorbing floors before merge rules exist would lose an absorbed event's effect.
- A component folding with `read(after)` could be given a rewritten event again as new.
- Rollback: the old mail positions stop advancing. An older release would reread mail above them; the once-per-id rule
  and the age window stop a second delivery, but stale drops would be counted.

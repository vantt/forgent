# Model of sync, clone-id closing and floors

Read this before phases 9, 16, 17 and 20. Code: `packages/store/rust/core/src/{sync,floor.rs}`, model and
scenarios in `packages/store/rust/model`.

## Result

No searched state breaks a promise, but only with rules the approved design does not have. As written, the design
can leave an acknowledged event on disk and never apply it.

## Rules added to the approved design

1. Events held above a gap are sent along with the set-aside ones. Without it, a restored disk never learns that
   another clone holds its later event.
2. Two floors with different events at one number: keep both hashes, joined by `+`. Keeping the smaller lost an effect.
3. Comparison hashes the whole run, not the last event, or copies that split earlier look equal.
4. A withdrawn event is kept until its rewritten copy is held. A rewritten event folds under its original clone,
   number and hash. The tie rule adds the hash after clone and number.
5. A closed id gets a further closing when its events sit above a gap.

## Departure from section 6.3

A floor does not lower its covered number; it only removes the withdrawn hashes. Lowering could strand later events
that only that floor holds. This is reasoned, not demonstrated. The owner settled it on 2026-12-27: keep the floor; it only moves forward.

## Left open

- A writer nobody remembers (disk restored to before its first write) is fixed only by declaring it lost.
- Ordered ledgers (work, questions) are not modelled for closing and waivers.

## For later phases

- `store.rs` `receive` still ignores anything at or below a floor. That is the G1 bug; it must call these rules.
- The functions need a whole ledger in memory.
- Any hash mismatch asks for that writer from number 1.
- Events above a gap are resent on every comparison.
- `reading::order_of` treats positions in other ledgers as present, unlike `store.rs`.
- The comment in `core/src/ports/peers.rs` still says "hash at each highest number".

## Bounds searched

Three clones, at most two messages in flight, one disk restorable; every everyday search ran to exhaustion
(about 2.9 million unique states in total). The larger ignored run stopped unfinished at 30 million generated
states per search with no violation.

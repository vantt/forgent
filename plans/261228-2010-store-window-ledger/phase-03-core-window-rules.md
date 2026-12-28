# Phase 3: core rules (snapshot, take in, append, delete, gated prune)

## Context
Design sections 4-6 and `plan.md`. Read `core/src/floor.rs`, `store.rs` (`due_for_durable`, `merge_rules`, `prune`,
`write` near the `seen` rule, `take_messages`, `settled_closings`), `sync/`.

## Files owned
`core/src/floor.rs`, `core/src/store.rs`, `core/src/window.rs`, `core/src/memory.rs`, `core/src/conformance.rs`,
`core/src/sync/*`, `core/tests/{store.rs,late_arrivals.rs,window.rs (new)}` and their `all.rs` line.

## Steps
1. `Floor` gains `dropped` per writer (defaulted, so old floors read): an event at or below it is counted and ignored.
   Merge takes the maximum. A covered number above `dropped` without a hash keeps today's meaning (withdrawn).
2. Snapshot: reuse `floor::place` over everything taken in, without touching the database; drop the hashes; set
   `dropped = covers`. No second snapshot format.
3. Snapshot and prune refuse (do nothing) unless every declared fold of the ledger has a `MergeRule` here.
4. One window pass over the port, in this order: take in every ref (merge snapshots, then events); append my
   unpublished events (and, on a new ref, the snapshot first) to the current end day; delete deletable refs of any
   machine only when (a) its content is taken in: no hole, nothing deferred, nothing set aside unread, and (b) my
   pushed snapshot in a ref that is not deletable covers it, appending a fresh one first if not. A failed lease: skip.
5. Local commits never pushed to an end day that has passed are discarded and their events appended to the current
   one: the period is when an event was published.
6. Keep a note of the positions covered by what this clone pushed. Prune of a window ledger removes only events older
   than N days and within that note; consumers keep what they have not taken.
7. A window event's `seen` names only its own ledger; no other ledger's event names a window position (today's test
   `durable == None` would include it).
8. Answer what is unpublished for a window ledger, for pace and status.
9. Memory adapter and a conformance function for the port, next to `durable_place`.

## Tests (core/tests/window.rs, memory port; one owning proof each)
Delete waits for a covering pushed snapshot, also with a hole and a deferred event; three clones, random order with
interleaved deletes and failed leases converge with every effect present; a late joiner equals a full observer; offline
for several periods then publishing; duplicate at or below `dropped`; skewed clock early and late; P<N; `seen` both
ways; no rules means no snapshot, no delete, no prune. `cargo test -p fgos-store-core`.

## Risk
Highest phase: a wrong coverage test loses data. Extend `packages/store/rust/model` only if a case is not reachable by
the random test (then own that directory too). A snapshot from a floor with a newer rule version: defer, never delete.

## Rollback
Dormant without a window declaration; `dropped` is ignored by older readers. Revert.

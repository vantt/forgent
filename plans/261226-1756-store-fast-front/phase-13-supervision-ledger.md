# Phase 13: Supervision and release checks: own ledgers, kept state

Capability: `code:implement`. Decisions: X5, X6, Y3, §6.6, §6.8, R9.

## Inputs
- Discussion `{#queue}`, §6.6, §6.8; `packages/supervision/rust/src/queue.rs` and the keeper's records;
  `apps/fgos/src/wiring/{supervision,session_write_publish}.rs`; `packages/supervision/contracts/event-streams.v1.json`.

## Files
`packages/supervision/**`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/session_write_publish.rs`.

## Steps
1. Declare `project:supervision` and `project:release-check` in this component's own contract file, and use the same folds over `project`
   while it is still written.
   Move by listed event type, never by the prefix `supervision.`: of the allocator's `supervision.ledger-*` events, holds
   and their releases go to `project:hold` (git, forever), the rest to `project:allocation` (`mergeable`, 2 days once it is off
   git), by the rules in `plan.md`, Neighbour, and a type nobody listed stays where it is.
2. Write the queue's fold as sets that only grow: raised, handled. When two machines raise one entry, the smallest key
   wins, so every machine sees one owner.
3. Write the keeper's fold as two sets by first hash: starts, and starts given back, each naming its start. The number of
   rounds is computed, never stored. "Latest" uses the step counter in the payload; age uses `ts`.
4. Move the green-check record out of the queue into its own module and ledger.
5. Read old and new ledger as one. Write the old one until every machine active in the last 30 days runs a release that knows
   the new one, then the new one. Keep checking the old ledger for new events for good: a machine on
   an old release may return after the 30 days and still write there.
6. Replace `Queue::fold` over all history with the kept state.

## Verify
`cargo test -p fgos-supervision` and `fgos coding test run --base store-fast-front/plan`. Pass: open entries equal those of the
old fold on the scratch copy of real data; arrival order never changes the state; a machine on the old release loses no
entry (R9);
for the allocator's ledger, if it is on main: merging two overlapping floors equals folding the union, under several present
epochs, claims and times; a late event reopens nothing; `fgos supervisor queue` opens only open entries.

## Rollback
Revert. Entries already in the new ledger: raise them again from its export before reverting.

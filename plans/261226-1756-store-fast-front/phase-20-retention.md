# Phase 20: Floors and retention

Capability: `code:implement`. Decisions: §6.6 (30 days: owner, round 19), §6.8, criteria 2 and 7; R2, R4, R5, G1-G6.

## Inputs
- Discussion §6.6, §6.8; the floor rules and model of phase 5; the mergeable folds of phases 13 and 15.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Place a floor per ledger and clone: the state, up to which number of each clone it covers, and the hash of each number
   covered; then delete the events below it in the same transaction. Ask nobody.
2. Prune only ledgers declared with a number of days and without a durable place, and never in the first 30 days after this
   clone's conversion, whatever the ledger's own number is: those days protect the way back.
3. Give a clone that is new, or was away longer than the retention, a floor from any clone plus what follows, and merge it
   with what it has. An event that arrives late never reopens a finished entry.
4. Lower a floor when a clone id is closed below it, and take the events again.
5. When a rule version changes on a ledger that has a floor, require the component's conversion from the old state; a clone
   that meets a version it does not know keeps its state and says that it is behind.
6. Send a floor through the sync code of phase 16, which this phase may change.
7. Fill `open/src/retention.rs`, which phase 12 already calls from the store's normal path, bounded per run. In this order: first delete the
   old files (phase 24 step 4), for every converted clone, also when retention is `forever`; then prune, and never while the old files are
   there, because a pruned ledger can no longer match them.

## Verify
`cargo test -p fgos-store-open -p fgos-supervision` with the mailbox crates. Pass: `catch_up` with three clones whose floors differ, a
clone away 40 days on a driven clock, and a deleted SQLite file; kept state equals the fold from the floor; killing the
process during pruning loses nothing above the floor; an ordinary store command after day 30 deletes the old files, and one before does not; with both due
at once the old files go and then the pruning runs.

## Rollback
Set retention to `forever`. Events already pruned do not come back on that clone; the state does not change.

# Phase 6: rebuild, status, export, way back

## Context
`open/src/{rebuild.rs (reads local_events of the own event ref),report.rs,export.rs,revert.rs}`; verbs are wired in
`apps/fgos/src/wiring/events.rs`.

## Files owned
`open/src/{rebuild.rs,report.rs,export.rs,revert.rs}`, `apps/fgos/src/wiring/events.rs`, `open/tests/window_verbs.rs`
(new). Shared test helpers belong to phase 5: add none to `common/`.

## Steps
1. Rebuild reads window refs (snapshots merged, then events), including this clone's own pushed and unpushed local
   refs, so what was never pushed survives a lost database.
2. Status reports per window ledger: days, period, live refs, unpublished count, and a ref that cannot be deleted
   with its reason. Read only; nothing added to doctor.
3. Export writes what the database holds and states that events below a floor are gone, naming the ledgers.
4. Way back to the older file form skips window ledgers, says so in its answer, and does not refuse the run because
   of them (today any non-git ledger refuses). Forever ledgers behave as today.
5. A ledger under a window declaration that already has history on the shared event ref is refused by name at the
   first pass or status (the class is set at birth). If the check needs core or sync code, hand it to the owner of
   that file through the controller.

## Tests (open/tests/window_verbs.rs)
Rebuild after deleting the database equals the state before; status fields; export note; way back with one window and
one forever ledger; born-elsewhere refusal. Use the pass from phase 3 directly, not phase 5's wiring.
`cargo test -p fgos-store-open --test window_verbs`.

## Risk
Way back leaves a window ledger's state behind for the file-era release: intended (design section 10), say it in the
answer and the spec.

## Rollback
Revert.

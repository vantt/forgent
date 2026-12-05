# Phase 6: Seam in the scheduling projection

Parked: needs set A's item record read port (workType, latest artifact and status, ceiling) on main; lifts: 261125-2137-domain-agnostic-item-component

Honors DB3 (the selector lives in the engine's scheduling projection; the supervisor only triggers) and DB5
(ceiling is one condition in the selector; past it, no record and "stopped at ceiling", no error, no question).

## Inputs
- Set A's read port on main (its contract and its `fgos backlog` read verb); read it only through that port.
- `src/workflow/records.mjs` (today: one record per open activity of a case), `src/workflow/case-verbs.mjs`
  (`fgos workflow records --json`), `packages/supervision/contracts/scheduling-record.v1.json` (`needs.kind`
  already allows `role`; a record without `needs` is judgement, as `records.mjs` already does for legacy gates).
- Phase 5's route table and phase 3's workflow `input`/`runner`.
- Set A's root stage list, to map each short workflow to the stage it enters.

## Footprint
`src/workflow/records.mjs`, `src/workflow/case-verbs.mjs`, `test/workflow/records.test.mjs`.

## Steps
1. Add `recordsOfItem({ item, domain })` beside `recordsOfCase` in `records.mjs`: for one item whose last
   workflow put out an artifact, look up `workflowFor[item.workType] ?? workflowFor["*"]` at
   `"<artifact>:<status>"`.
2. Ceiling first: if the next workflow's first stage is past `item.ceiling` on set A's stage list, emit no
   record; expose `stoppedAt: "ceiling"` on the item's projection for display. Not an error, not a question.
3. One `should`, no `mayInstead`, workflow `runner.kind: role` → `{ item, step: <workflow id>, needs: { kind:
   "role", ref: <role> } }`; `runner.kind: case` → `needs: { kind: "capability", ref: <capability> }` as case
   records do today.
4. Several routes, `mayInstead`, or no row → `{ item, step: "next-workflow" }` with no `needs` (judgement);
   carry the listed routes in the record's existing fields only if the contract allows; otherwise the
   supervisor reads them from the table. Never guess.
5. Wire into `fgos workflow records --json` so the keeper's `workflow-cases` source carries item records
   unchanged (no contract change). The engine still knows no portfolio: it decides one item from that item's
   record.
6. Tests in `test/workflow/records.test.mjs` (owning proof of the projection): one-route role record;
   one-route case record; several routes → judgement; no row → judgement; past ceiling → no record and
   `stoppedAt: "ceiling"`; DB7 new items (`discoveredFrom`) yield no chained record.

## Verify
`node --test test/workflow/records.test.mjs` passes; `npm test` and `cargo test -p fgos-supervision` green.

## Rollback
Revert the commit.

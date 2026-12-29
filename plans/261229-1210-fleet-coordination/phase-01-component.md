# Phase 1: component, declarations and the pure judgement

## Inputs
`plan.md` (design choices); discussion §4 D1, D2, D6, D23, D24 and §6 "Cửa nhận"; main (message-types plan landed):
`packages/message-bus/contracts/channels.v1.json`, `apps/fgos/src/wiring/message_bus/declared.rs` (declarations built in
with `include_str!`), `packages/store/contracts/ledger-declaration.schema.v1.json`.

## Files
The footprint of row 1.

## Steps
1. Write the crate skeleton, the contract files and a short `docs/platform/fleet-coordination/spec.md` (ownership) first:
   `declare` checks a row against the files it names. Then `fgos coding authority declare --kind component` for
   `fleet-coordination` (`--approved-by discussion:ds-j63lxb55ws#D1`) with owns and mustNotOwn from D1 and D23; declare the contracts of
   the Authority map; state in the `message-bus` row that it keeps no name list (`--update`). A worker runs `declare`: a
   lead head is answered `ask`.
2. Crate `fgos-fleet-coordination`: parse the owners' `fleet-operations.v1.json` (name, kind, meaning, args with closed
   types: id, enum, agent name; no free string or path; answer fields) and the allow list `remote-operations.v1.json`.
3. Judgement as a pure function over facts, in the order of §6: declared and listed; kind matches the channel; fields
   match exactly (unknown field refused); the call id has the closed id shape (it names a claim, a ticket and a reply
   directory) and the sender name fits a ticket role; project present; for a command switch on and id new; for a start,
   design choice 10. One refusal word per step.
4. Record types (`fleet-coordination.command-accepted`, `.command-refused`, `.command-settled`, `.query-refused`), the
   ledger declaration and the fold `fleetCalls` (same state for the same events in any order). Each command record carries: call id, proven sender machine, receiving
   machine (the ledger merges across machines), `requestedBy`, operation, args, outcome, ticket id.
5. Guard tests: the list equals the table in `plan.md`; no listed operation maps to a `closedReads` or `cageReads` verb;
   channels of type `command` are exactly `fleet-command`, with `receiver` and `reason`.

## Verify
`cargo test -p fgos-fleet-coordination`; `fgos coding authority check --diff main`;
`fgos coding test run --base <branch point>`.

## Rollback
Delete the crate and revert the model rows.

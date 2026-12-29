# Phase 11: The board and the plans view

Capability: `code:implement`. Decisions: D13, D23. Criteria 14, 15, 16, 19, 20.

## Inputs
- `board.v1.json`; `collect_records`; `PlansView` and its readers (`git grep 'supervisor plans'`).

## Files
`packages/supervision/**`, `apps/fgos/Cargo.toml`, `apps/fgos/src/**`,
`apps/fgos/tests/**`, the command manifest and routes, the head permission table and its test, `test/rust-host/**`.

## Steps
1. Build the board from the keeper's records, the ledger, the claims, the rooms and the value order: a pure view in the
   allocator module, no new collector and no stored copy. Group entries by item.
2. Add `fgos supervisor board [--machine M] [--phase W] [--limit N] [--after <item>] --json`. An answer says how many rows it left
   out and how to get them, and stays under 60,000 bytes with 700 items.
3. Print, per item: order, phase, machine and the rule that chose it, why it waits. Then per phase its running count and queue and
   the limit that holds the flow; per machine its room, the age of that number and how old
   this machine's view of the other one's ledger is; the projects counted for the person.
4. Make `supervisor plans` the board filtered to the phases whose input is a plan, with the reason of each hold. Keep the
   JSON fields its readers use (every field of `PlansView::json` today; `admissible` now means "on this machine's list"); delete the old row builder.
## Verify
`cargo test -p fgos --test allocator_board`,
`cargo test -p fgos --test supervision_verbs`, then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: every document
validates against `board.v1.json`; no reader of `supervisor plans` lost a field.

## Rollback
Revert.

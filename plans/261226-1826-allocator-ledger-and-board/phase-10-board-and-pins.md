# Phase 10: The board, the plans view, pins in plain words

Capability: `code:implement`. Decisions: D10, D13, D23. Criteria 9, 10, 11, 12, 14, 15, 16, 19, 20.

## Inputs
- `board.v1.json`; `collect_records`; `PlansView` and its readers (`git grep 'supervisor plans'`); `set` and
  `set_artifact_hosts` (`backlog_door.rs`); `survey` (`packages/identity/rust/src/presence.rs`) for the known machines.

## Files
`packages/supervision/**`, `packages/work-item/contracts/backlog-door.v1.json`, `apps/fgos/Cargo.toml`, `apps/fgos/src/**`,
`apps/fgos/tests/**`, the command manifest and routes, the head permission table and its test, `test/rust-host/**`.

## Steps
1. Build the board from the keeper's records, the ledger, the claims, the rooms and the value order: a pure view in the
   allocator module, no new collector and no stored copy. Group entries by item.
2. Add `fgos supervisor board [--machine M] [--phase W] [--limit N] [--after <item>] --json`. An answer says how many rows it left
   out and how to get them, and stays under 60,000 bytes with 700 items.
3. Print, per item: order, phase, machine and the rule that chose it, why it waits. Then per phase its running count and queue and
   the limit that holds the flow; per machine its room and the age of that number; the projects counted for the person.
4. Make `supervisor plans` the board filtered to the phases whose input is a plan, with the reason of each hold. Keep the
   JSON fields its readers use (`admissible`, `headName`, `leadLive`, `overlaps`); delete the old row builder.
5. Resolve `--host` and `--prefer-host` from a short name or an id to the id. An unknown one is refused `host-unknown` with the
   known machines. A name two machines share is refused with both ids.
6. Let a pin on the row reach its discussion and plan when it is read, not by copying it: `plan_on_record` does so for plans.
7. Answer a pin, and `backlog show`, in words: the machine of the next phase, its room or silence, the items ahead there, what
   still runs elsewhere, the undo command. The host composes this; `fgos-work-item` learns nothing of supervision.

## Verify
`cargo test -p fgos --test allocator_board`, `cargo test -p fgos --test backlog_door`,
`cargo test -p fgos --test supervision_verbs`, then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: every document
validates against `board.v1.json`; with an empty ledger the `backlog` answers equal the recorded ones apart from the new words.

## Rollback
Revert. A pin already stored is an id, as before.

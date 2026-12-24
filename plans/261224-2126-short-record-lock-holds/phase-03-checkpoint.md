# Phase 3: Checkpoint, session write and withdraw

Capability: `code:implement`. Serves criteria 1, 2 and 3.

## Inputs

- `../../apps/fgos/src/wiring/backlog_checkpoint.rs`: `checkpoint`, `render`, `land_and_settle`, `land_reverse_loaded`,
  `with_record_port`, `StoreSnapshot`, `checkpoint_load`, `checkpoint_settle`, `ask_through_cli`.
- `../../apps/fgos/src/wiring/backlog_host.rs`: `index_inputs`, `RenderLedger`.
- `../../apps/fgos/src/wiring/supervision.rs`: `run_withdraw`. `../../packages/land/rust/src/land.rs`: `with_target_slot`.
- `../../packages/supervision/rust/src/pending.rs`: both `clear` functions remove only the entries they are given.

## Files this phase may write

The footprint of row 3 in `plan.md`.

## Steps

1. Sync under the merge slot with the record lock free. Then take the lock, read pending files, pending widens and events
   into one snapshot, and let it go.
2. Make every later read of the attempt use that snapshot: the done plans, the closes, the load, the render and the
   index (`index_inputs` reads the store by itself today).
3. Land with the lock free.
4. Settle each deferred store write under its own hold, with the target's snapshot version as base; a second write to the
   same target follows the version the first one left. A stale base leaves the target without a render record and adds
   one warning. File owner questions with no lock held. Clear pending entries and save the render ledger under the merge
   slot, which every writer of that ledger holds.
5. Give `land_reverse_loaded` the same order: slot, sync, short snapshot, load, land, settle.
6. In `run_withdraw`, take the merge slot through the land door before the record lock. A busy slot refuses `lock-busy`
   with nothing changed.
7. Update the module header of `backlog_checkpoint.rs`.

## Verify

`cargo test -p fgos --test backlog_checkpoint --test supervision_verbs --test session_write_publish`, then
`fgos coding test run --base 261224-2126-short-record-lock-holds/plan`. Pass: all green, with the assertions
of the two existing tests named in the risk map unchanged.

## Rollback

Revert the phase commit.

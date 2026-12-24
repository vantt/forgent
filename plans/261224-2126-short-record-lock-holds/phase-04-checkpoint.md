# Phase 4: Checkpoint, session write and withdraw

Capability: `code:implement`. Serves criteria 1, 2 and 3.

## Inputs

- `../../apps/fgos/src/wiring/backlog_checkpoint.rs`: `checkpoint`, `render`, `land_and_settle`, `land_reverse_loaded`,
  `with_record_port`, `StoreSnapshot`, `checkpoint_load`, `checkpoint_settle`, `ask_through_cli`.
- `../../apps/fgos/src/wiring/backlog_host.rs`: `index_inputs`, `RenderLedger`.
- `../../apps/fgos/src/wiring/supervision.rs`: `run_withdraw`. `../../packages/land/rust/src/land.rs`: `with_target_slot`.
- `../../packages/supervision/rust/src/pending.rs`: both `clear` functions remove only the entries they are given.

## Files this phase may write

The footprint of row 4 in `plan.md`.

## Steps

1. Under the merge slot, with the record lock free: sync, then read the record. Take the lock, compare the position, list
   pending files and widens, let go; on a changed position read again, for at most 30 s, then refuse
   `lock-busy` with nothing changed. That is the attempt's one snapshot.
2. Make every later read of the attempt use it: the done plans, the closes, the load, the render and the index
   (`index_inputs` reads the store by itself today). Land with the lock free.
3. Settle the deferred store writes in short holds, with the target's snapshot version as base; a second write to one
   target follows the version the first one left. All their waits share 30 s. A write that is stale or out of time adds a
   warning and leaves its target without a render record; this now covers `Import`, `SetArtifact` and the supervision
   claim too, not only `Close` and `SetStatus`.
4. Save each render with its position in the real stream: for each target the first event on it or its
   phases (as `belongs` in `diff.rs`) that is neither in the snapshot nor written by this settle, or the end. The proof of
   criterion 2 includes a write on another row during the land, followed by a hand edit that must import with no question. File owner questions with no lock held. Clear pending entries and save the ledger under the
   merge slot.
5. When a widen that was landed is no longer pending at the clear, add a warning: an older binary withdrew it meanwhile.
6. Give `land_reverse_loaded` the same order: slot, sync, snapshot, load, land, settle.
7. In `run_withdraw`, take the merge slot through the land door before the record lock, both inside one deadline. Answer
   `merge-slot-busy` as `lock-busy`, with nothing changed.
8. Update the module header of `backlog_checkpoint.rs` and the comment of `widen_refusal`, which say what runs under the lock.

## Verify

`cargo test -p fgos --test backlog_checkpoint --test supervision_verbs --test session_write_publish`, then
`fgos coding test run --base 261224-2126-short-record-lock-holds/plan`. Pass: all green, with the assertions
of the two existing tests named in the risk map unchanged.

## Rollback

Revert the phase commit.

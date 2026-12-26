# Phase 12: Pins in plain words

Capability: `code:implement`. Decisions: D1, D10. Criteria 9, 10, 11, 12.

## Inputs
- `set` and `set_artifact_hosts` (`apps/fgos/src/wiring/backlog_door.rs`); the pin in force of phase 5; the board of phase 11;
  `survey` and `Line` (`packages/identity/rust/src/presence.rs`), which carries no short name today.

## Files
`apps/fgos/src/**`, `apps/fgos/tests/**`, `packages/identity/rust/src/presence.rs`, `packages/identity/rust/tests/{presence,live}.rs`,
`packages/work-item/contracts/backlog-door.v1.json`, `packages/supervision/**`, the command manifest and routes, `test/rust-host/**`.

## Steps
1. Give the known machines with id and short name: the presence record holds both.
2. Resolve `--host` and `--prefer-host` from a short name or an id to the id. An unknown one is refused `host-unknown` with the
   known machines, and nothing is written. A name two machines share is refused with both ids.
3. Answer a pin, and `backlog show`, in words: the machine of the next phase, its room, fullness or silence, the items ahead there, what
   still runs elsewhere, the undo command. The host composes this; `fgos-work-item` learns nothing of supervision.
4. Raise one owner notice, with the unpin command, for an item waiting for a silent pinned machine, claimed or not.

## Verify
`cargo test -p fgos --test backlog_door`, `cargo test -p fgos-identity`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: with an empty ledger the other `backlog` answers equal the
recorded ones apart from the new words.

## Rollback
Revert. A pin already stored is an id, as before.

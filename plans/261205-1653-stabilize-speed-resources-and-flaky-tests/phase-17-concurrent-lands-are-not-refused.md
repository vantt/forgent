# Phase 17: Two lands at once are not refused, and a backlog add waits for the merge slot

Capability: `code:implement`. Row: `p-kocmvdgak7`. Added by the owner's standing order of 2026-12-06 10:11, relayed by
the secretary and lead:SUPERVISOR: handle this early, as a phase of A2 beside phase 9. It shares no file with phase 9
(which edits `packages/supervision/rust/src/land.rs`, not the git crate's).

## Facts

- `packages/git/rust/src/land.rs` (about :556-577): a land that holds the merge slot walks the active WAL chains of
  its destination. For another writer's pre-attempt chain (`Intent`, `Prepared` or `LandVerified`) it refuses
  `land-abandoned-writer-mismatch` unless the process judge proves that writer dead. A live writer that has written
  its Intent and is still waiting for the slot therefore refuses the holder. p-m5m2gjh2mt (done) handled only the
  dead-writer case.
- Seen on 2026-12-06: this plan's phase 3 land (`c-33941-1796523542712`) was refused this way while another land of
  this lead was in flight; A1 phase 1 was refused three times (`c-117156`, `c-115425`, `c-115624`, `c-119892`), about
  40 minutes lost.
- `fgos backlog add` publishes through `apps/fgos/src/wiring/session_write_publish.rs`, whose catch-up waits at most
  `CATCH_UP_SLOT_WAIT_MS` (5 s) for the merge slot and then gives up with `merge-slot-busy`.

## Files

`packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `apps/fgos/src/wiring/session_write_publish.rs`,
`apps/fgos/tests/session_write_publish.rs`.

## Steps

1. The slot holder never refuses because of a live writer's pre-attempt chain that does not hold the slot: such a
   chain belongs to a writer still waiting for the slot, so the holder leaves it open and goes on (it is closed by its
   own writer, or as abandoned once the judge proves that writer dead, as today). A chain whose writer is unknown keeps
   today's refusal; the dead-writer close is unchanged.
2. A test in `packages/git/rust/tests/land.rs` runs two concurrent lands, one waiting for the slot with its Intent
   written, and shows both land without `land-abandoned-writer-mismatch`.
3. `fgos backlog add` (the session write publish) waits for the merge slot up to the same busy ceiling the land door
   uses (`BUSY_CEILING_MS`) instead of 5 s, and still answers `merge-slot-busy` past it. The owning test in
   `apps/fgos/tests/session_write_publish.rs` is extended, not duplicated.

## Verify

`cargo test -p fgos-git --test land` and `cargo test -p fgos --test session_write_publish` pass; the new concurrent
case fails on the old code.

## Rollback

Revert the phase commit.

# Phase 5: git recover and backlog add wait for the merge slot

Capability: `code:implement`. Row: `p-yiowsownsw`, items 1 and 3 (`git recover`, and the rest of `backlog add`). Phase
6 carries item 2 (the planner claim).

## Facts (main at 01ab020e9b)

- `BUSY_CEILING_MS` is 15 minutes (`packages/holder-lock/rust/src/lib.rs:18`). The CLI land door passes it
  (`apps/fgos/src/wiring/supervision.rs:4730`), and so do head tickets (`packages/run-supervisor/rust/src/head_request.rs:224`).
- `fgos git recover` (`apps/fgos/src/wiring/git_incidents.rs:576-581` calls `recover_git_operations`,
  `packages/git/rust/src/incidents.rs:757`) waits 0 ms at every slot it takes. That happens in three places:
  - `settle_pending_chain` (:865-898) reaches `recover_land`, which forwards `recover_land_within(..., 0)`
    (`packages/git/rust/src/recovery.rs:261`, `packages/git/rust/src/land.rs:2244-2256`).
  - `free_retained_land` (:900) calls `acknowledge_land`, which forwards `acknowledge_land_within(..., 0)`
    (`land.rs:2757-2766`).
  - `release_dead_writer_land` hard-codes `acquire_or_busy(..., 0, "merge-slot-busy")` (`land.rs:2736`).
- Speed phase 17 made `backlog add` wait the ceiling for a plain CLI call, but only in the catch-up
  (`apps/fgos/src/main.rs:563-573`, `publisher_waiting`). The publish step still uses `WAIT_MS = 30_000`
  (`apps/fgos/src/wiring/session_write_publish.rs:36`, :552-553, :602).
- Inside a head (`FGOS_HEAD_ROLE` set), a verb forwarded through the head socket is killed at `VERB_TIMEOUT` = 60 s
  (`head_request.rs:49`). Those calls keep a short wait, the same split `main.rs:567` already makes.
- Plan `261207-1357` also edits `packages/git/rust/src/land.rs` and `session_write_publish.rs`. This phase changes
  only the wait arguments named above.

## Files

`packages/git/rust/src/incidents.rs`, `packages/git/rust/src/recovery.rs`, `packages/git/rust/src/land.rs`,
`packages/git/rust/tests/incidents.rs`, `apps/fgos/src/wiring/git_incidents.rs`,
`apps/fgos/src/wiring/session_write_publish.rs`, `apps/fgos/tests/session_write_publish.rs`,
`changelog.d/261207-1726-recover-and-backlog-add-wait-for-slot.md`.

## Steps

1. `recover_git_operations` takes a `slot_wait_ms` and passes it to `recover_land_within`, `acknowledge_land_within`
   and `release_dead_writer_land`, which loses its hard-coded 0. The verb passes `BUSY_CEILING_MS` on a plain CLI call
   and keeps 0 under `FGOS_HEAD_ROLE`. A busy slot past the wait still answers `kept: merge-slot-busy`.
2. The publisher built by `publisher_waiting(ms)` uses `ms` for the publish step's slot wait too, not only the
   catch-up. The head publisher keeps its short waits.
3. Changelog fragment.

Tests, one owning proof per door, extending what exists. `packages/git/rust/tests/incidents.rs` gets a recover that
finds the slot held, the holder releasing it within the wait, and the operation recovered. The case beside
`apps/fgos/tests/session_write_publish.rs:354` covers the publish step: a held slot freed within the wait leads to a
published row. Use a short test ceiling through the existing `publisher_waiting(ms)` argument, not an env switch.

## Verify

`cargo test -p fgos-git --test incidents` and `cargo test -p fgos --test session_write_publish` pass. The new cases
fail on the old code.

## Rollback

Revert the phase commit.

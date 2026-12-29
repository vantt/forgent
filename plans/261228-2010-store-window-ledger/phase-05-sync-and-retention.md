# Phase 5: sync and retention call the window pass

## Context
`open/src/transfer.rs` (`sync_at`, `exchange`, `take_in`, `SyncRecord`), `pace.rs` (`overdue`, `due`),
`retention.rs`, `durable.rs`, `door.rs`.

## Files owned
`open/src/{transfer.rs,pace.rs,retention.rs,durable.rs,door.rs}`, `open/tests/window.rs` (new), `open/tests/common/`.
(Phase 6 owns the other `open/src` files.)

## Steps
1. `exchange` runs the window pass for each declared window ledger after the event-ref work, on the same remote
   grant and pinned URL, outside the store lock. Its errors go to the sync record as warnings for that ledger and
   never stop forever ledgers.
2. No remote, `no_push`, or the way-back hold: take in only, or nothing; never delete.
3. Pace and `unpublished_since` count unpublished window events, so a clone with only those still syncs in time.
4. A write of a `sealOnWrite` window type triggers the same early publish as today's git types.
5. Daily retention: window ledgers prune through the gated core call with the declared days (their recorded policy
   says forever). Conversion protection stays.
6. A clone that never reaches origin prunes nothing and keeps working.

## Tests (open/tests/window.rs, real git, two or three clones, injected clock)
Publish and receive; a period rolls and a new ref starts with a snapshot; refs deleted on origin, locally and as
mirrors; offline through several periods then converge; window trouble leaves a forever ledger syncing; paced clone
publishes window-only work; retention keeps unpublished events. `cargo test -p fgos-store-open`.

## Risk
Sync cost grows with refs (machines x (N/P + 1)): one listing call per sync, fetch only changed tips. Existing sync
tests must stay green unchanged.

## Rollback
No window ledger declared: the loop is empty. Revert.

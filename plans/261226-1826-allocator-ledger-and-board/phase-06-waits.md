# Phase 6: Waits, giving up room, cycles

Capability: `code:implement`. Decisions: D12, D16, D17. Criteria 16, 17, 18.

## Inputs
- Phase 4's core; the discussion §6 "Tự nhường khi cạn chỗ".

## Files
`packages/supervision/rust/src/allocator/{mod,waits}.rs`, `packages/supervision/rust/tests/{all,allocator_waits}.rs`.

## Steps
1. Build the graph from the ledger's waits and from the queues of the heavy steps in the snapshot. `dependsOn` is read beside it,
   never copied into it.
2. An unstarted item others wait for goes ahead of every other unstarted item, and enters the ledger if it is not there. It
   still needs triage, approval and its pinned machine; when it cannot start, say what it lacks and raise it once.
3. Pause only when the machine is out of room of that kind and a running item waits for another that needs it. Never pause one
   that waits for nothing or is inside a heavy step.
4. Of two running items at the same heavy step on one machine, the later in that step's own queue waits. It gives up its lead
   slot, so another plan may start, and keeps its session and seat: its ticket is already queued and dies with the session.
5. When a wait ends, resume the item at the head of its machine's list, before any unstarted one.
6. A cycle is raised once, naming its items; a wait on a `failed` item stays and is raised once.
7. Guard against flapping: an item resumed in this run is not paused in the same run, and a pause needs a waiting item that can
   really use the room now.

## Verify
`cargo test -p fgos-supervision allocator_waits`, then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: driven over
a simulated clock, every waiting item runs again in the end, and with room free no pause is ever decided.

## Rollback
Revert.

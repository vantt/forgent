# Phase 18: Three machines, two projects

Capability: `code:implement`. Decisions: criteria 3 and 12.

## Inputs
- `apps/fgos/tests/message_bus_world/mod.rs` (two machines on one host); `reports/model.md`; phases 16 and 17.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Extend the world to three machines, two projects, and two clones of one project on one machine.
2. Prove A to C through B with A and C not linked; lost, repeated and reordered items; a machine off; a link cut and restored.
3. Replay each counterexample of the model against the real store.
4. Prove that events of project B never reach the machine without it, and that B's new events pass A's catch-up.
5. Run one machine on the previous release's real binary throughout, also while a clone id is closed and events are written
   again: the old release must not apply both copies. If it does, a rewritten event reaches git only when every active machine
   runs the new release, and the ledger says that it waits.
6. Run the way back on a clone that holds an event which came only over the link, while its peer never stops sending: it ends, that
   event is on origin, and the previous release's real binary reads it there.
7. Fix what this finds in the store's sync code, which this phase owns; phases 19 to 21 start after it.

## Verify
`fgos coding test run --base store-fast-front/plan`. Pass: criteria 3 and 12; step 6; a write is readable on the others in under 5 s,
p95 over 100 writes.

## Rollback
Revert.

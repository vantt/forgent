# Phase 8: The link carries events

Capability: `code:implement`. Decisions: §6.10, criterion 12.

## Inputs
- Discussion §6.10; `packages/message-bus/contracts/channels.v1.json`; `packages/message-bus/rust/service/src/{decide,item,outbox,deliver}.rs`;
  `docs/platform/message-bus/spec.md`; `apps/fgos/tests/message_bus_world/mod.rs`.

## Files
`packages/message-bus/**`, `apps/fgos/tests/message_bus.rs`, `apps/fgos/tests/message_bus_world/**`.

## Steps
1. Add the channel `events` (receiver `store`): cast, each item delivered, body up to 49,152 bytes, so a frame with its
   envelope stays under 65,536. Its body is opaque to the bus.
2. Add the sending clone's id to the frame and the item, optional so an older peer still reads the frame. It is the sending
   machine's own statement: use it for routing, never to grant anything.
3. Deliver to the clone the body is for when the item names one, else to every clone of the project on this machine.
4. Give `events` its own delivery slot per project directory, so it never takes the slots of `mail`.
5. Share turns between projects on one link, and inside a project let an item marked `catch-up` wait for new ones. Queue
   and rate limits count per machine and project.
6. Give each channel its own cap in the outbox and the peer queue. Today one outbox holds 500 items and drops the oldest
   cast item, and a peer queue holds 200, so catching up would push out notices. A catch-up sender has at most 32 items
   unconfirmed and sends more as they are confirmed.
7. A peer that does not list `events` in its hello gets none; the sender learns it, so the store can fall back to git. This says only what the bus
   understands: a project on an older release still answers `unknown-channel`. Whether a clone is reachable is decided by the
   store, from a recent number exchange with that clone (phase 16).

## Verify
`cargo test -p fgos-message-bus -p fgos-message-bus-program` and `fgos coding test run --base store-fast-front/plan`. Pass: with
project A sending 1,000 catch-up items, an item of project B is handed over within one turn; a peer of the previous contract
still exchanges mail; 2,000 catch-up items evict no notice; an item for a project the peer does not have is never sent to it.

## Rollback
Revert; no sender uses the channel before phase 16.

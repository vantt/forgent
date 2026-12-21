---
id: ds-czb3fvckeo
title: "Host-aware claims and orchestration events: host id on every claim and coordination event, and pinning an item to a host"
status: open
source:
  - p-4eaehl47am
created: 2026-12-21
---

# Host-aware claims and orchestration events

## 1. Opening request (owner via Miu, 2026-12-21)

Upgrade the claim mechanism, and make every watcher, keeper and supervisor coordination event carry the id of the
host it came from, so orchestration decides by machine and one machine never takes work another already holds.

Use cases the owner named:
- Before an item is claimed or handed out, the owner can hint which machine will do that item.
- The owner can pin the whole lifecycle of an item to one machine; only after that machine releases it may another
  machine take it.

## 2. Starting points for the shaper

- `fgos backlog claim` (ref on origin under refs/fgos/claims, refusal `held-other-machine:<host>`).
- The supervision event queue, watcher and keeper records.
- Open questions to settle: where the pin lives (an item fact or the claim ref); how the owner writes it; what
  happens when the pinned machine is dead or gone; how orchestration reads filter by host.
- Evidence seen today: rows and a workflow case that exist only on fg-server blocked the supervisor on fg-server2
  (checkpoint-row-invalid; q-fserjjgffs).

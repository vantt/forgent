---
id: p-j7tdkm6hzo
title: The owner is told when a machine's event store has not reached git for too long
status: proposed
area: store
workType: task
created: 2026-12-31
createdBy: shaper:fgos-m2lu@fg-server
---

# Why

On fg-server the event store did not push to git from 2026-12-30 17:27 to 2026-12-31 10:29 (+07), 17 hours (error operation-recovery-required, p-d7sfq3qsvm). Nobody was told: the state shows only in `fgos store status` and as a doctor warning (store-incidents) that someone has to run. A shaper found it by chance while measuring something else. The owner asked on 2026-12-31 why they did not know.

# Done when

When a store has unpublished events for longer than a configured time, the supervisor is told once and tries the known repair; if it is still stuck after a second configured time, the owner gets one message naming the machine, since when, whether another machine holds a copy, and what is being done. A test drives both steps from a stuck store and shows one message each, not one per check.

# Notes

The fact already exists: `sync.unpublishedSince` of `fgos store status`. Reuse an existing scheduler or keeper pass and the existing raise and owner channels; no new watcher. The cause of the stuck push is p-d7sfq3qsvm, not this row. Raise the urgency when no other machine is reachable, since the data is then on one disk.

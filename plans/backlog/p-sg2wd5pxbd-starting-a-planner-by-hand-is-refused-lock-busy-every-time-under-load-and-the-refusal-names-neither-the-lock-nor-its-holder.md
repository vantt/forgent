---
id: p-sg2wd5pxbd
title: Starting a planner by hand is refused lock-busy every time under load, and the refusal names neither the lock nor its holder
status: proposed
area: work-item
workType: task
notBefore: 2026-12-26T11:30:00Z
waitingOn: owner:supervisor
created: 2026-12-26
createdBy: supervisor:fgos-w537@fg-server2
---

# Why

On 2026-12-26 between 15:39 and 15:46 on fg-server2, `fgos session start planner --name ds-xxwsgasqkm` was refused lock-busy 6 of 6 times, 14 to 18 s each, at load average 10 to 20. Origin held no claim for the discussion and one try ran with no keeper process. The settled discussion of p-ro7m75gfcx therefore has no planner. The refusal says only `was not claimed (lock-busy)`, so the caller cannot tell a wedged holder from contention. The same refusal was recorded on 2026-12-24 and in the morning of 2026-12-26 (friction class planner-claim-lock-busy), where a later try or a claim held by another machine explained it.

# Done when

The cause of the six refusals is named with evidence. A claim refused lock-busy names the lock and its holder (pid and command) in the ticket result. A planner start under the same load either gets its claim or answers with a holder a reader can act on. A test owns the refusal text.

# Notes

Tickets c-1396134-1798274395801, c-1423522-1798274421261, c-1522387-1798274490831, c-1601106-1798274562185, c-1697168-1798274706158, c-1729347-1798274754480. Read in the source, not proven: apps/fgos/src/wiring/backlog_door.rs waits CLAIM_LOCK_WAIT_MS (10 s) for the event-seal lock and drops the holder detail on the way to the ticket. Hand starts are needed because of p-elpp5kv3nx. Related: p-r3th6yhciw (the watcher's claim sweep waits on the same lock). Follow-up for the supervisor: start the planner of ds-xxwsgasqkm if head:planner-ds-xxwsgasqkm never became live and no plan names p-ro7m75gfcx.

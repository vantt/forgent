---
id: p-psb6nbdcin
title: The machine presence heartbeat fails when a local lock is busy, so a live machine can look dead to the others
status: proposed
area: identity
workType: bug
created: 2026-12-24
createdBy: shaper:fgos-bpbk@fg-server2
---

# Why

A machine whose presence on origin is silent for supervisor.claimTakeoverAfterSec (default 1800 s) may lose its unpinned claims to another machine. Measured on fg-server2 on 2026-12-24 from .fgos/runtime/scheduler/presence.log (2489 lines): 479 published, 1782 not due, 227 errors, of which 189 are lock-busy after a 10 s wait, 31 git-wal-unreadable, 4 resource-busy, 3 others. Over the last 400 presence commits the gap is 5.2 min at the median and 7.3 min at p90, with gaps of 15, 16 and 20 min on 2026-12-24 and one of 41 min (2026-12-22 16:24 to 17:05 UTC, cause unknown: a failing heartbeat or the machine being off). A wrong takeover does not damage main, because the old holder is refused claim-lost, but the work is done twice.

# Done when

1. The cause of the 41 min gap and of the lock-busy errors is named from evidence: which lock, who holds it and for how long. 2. Publishing presence no longer waits on a lock that a land or an event seal holds for long, or it retries soon enough that on a machine that is up the gap between two publishes stays under 10 min through a day of normal work, measured from the presence ref. 3. A machine that is up but cannot publish for more than half of the takeover time raises one event on that machine. 4. The takeover rules and the fencing by epoch are unchanged.

# Notes

Source: owner ok in ds-dewrrfsb7k round 22, 2026-12-24. Neighbours: p-r3th6yhciw (the watcher tick claim sweep waits on the event-seal lock), p-kmxllnn47a (claim and presence reads touch origin once for all refs), p-djw435fsb4 (the Git journal ledger grows, may explain git-wal-unreadable), p-6xmkj55ktp (live proof of host-aware claims). fgosd will give a steadier pulse but does not remove this lock wait. Not checked: other machines.

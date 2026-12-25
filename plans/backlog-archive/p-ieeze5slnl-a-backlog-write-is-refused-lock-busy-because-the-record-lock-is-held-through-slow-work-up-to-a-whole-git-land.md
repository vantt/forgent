---
id: p-ieeze5slnl
title: A backlog write is refused lock-busy because the record lock is held through slow work, up to a whole git land
status: done
statusC: done
area: work-item
workType: task
created: 2026-12-24
createdBy: shaper:fgos-ozcg@fg-server2
---

# Why

Owner, 2026-12-24, in the ds-tavwapf4xk chat: add an item for lock-busy. On fg-server2 that day four backlog adds in a row, over about a minute, were refused lock-busy on work-item-record after waiting 10 s each. A head that only wants to write one row has to retry by hand, and a write that nobody retries is lost.

# Done when

No holder keeps work-item-record while git, the network or a merge slot is waited on; the lock covers only the short read-and-append. A write that meets a busy lock is queued or retried by the door itself, and the caller gets one clear answer. The refusal names the holder's verb and how long it has held. The time each lock is held is recorded, and the longest hold of work-item-record in a day of normal use is under one second.

# Notes

Read in code: fgos backlog checkpoint takes the trunk's merge slot, then work-item-record, and keeps both while it renders, lands through git and settles (apps/fgos/src/wiring/backlog_checkpoint.rs, module comment and CheckpointPort.hold). Whether a checkpoint was the holder in the four refusals was not proven: the refusal says only pid=2157303 verb=fgos backlog. Same pattern on another lock: 251 lines in .fgos/runtime/scheduler/detect.log of claims: presence-unavailable: lock-busy after 10,000 ms (p-r3th6yhciw). A test fails for the same reason: p-ln6kvsltgm. The checkpoint holds the lock so no write slips between render and settle; a fix has to keep that, for example by rendering from a fixed version and settling against it. Related: p-n6navlplnv, and the row on ledgers and git.

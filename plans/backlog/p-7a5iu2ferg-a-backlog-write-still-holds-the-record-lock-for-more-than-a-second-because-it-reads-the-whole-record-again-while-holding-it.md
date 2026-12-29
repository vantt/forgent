---
id: p-7a5iu2ferg
title: A backlog write still holds the record lock for more than a second because it reads the whole record again while holding it
status: proposed
area: work-item
workType: bug
notBefore: 2026-12-29T06:28:00Z
created: 2026-12-25
createdBy: planner:fgos-mqfh@fg-server2
---

# Why

Plan 261224-2100-work-item-record-lock-short-holds took git, the network and the near-duplicate search out of the work-item-record hold, but the live target of under one second is missed. On fg-server2, in the first three hours after the release of 2026-12-25 10:17 (+07), .fgos/locks/work-item-record.lock.holds.jsonl holds 64 holds: median 954 ms, 28 over 1 s, 3 over 10 s, longest 25,849 ms (keeper run). By verb, median and longest: keeper run 3.8 s and 25.8 s, workflow start 3.2 s and 4.5 s, backlog add 1.3 s and 3.8 s, backlog set 0.8 s and 14.0 s, backlog link 1.1 s and 2.3 s. Other writers wait 30 s and are then refused lock-busy.

Likely cause, from reading the code, not profiled: Door::append_all (apps/fgos/src/wiring/backlog_door.rs) reads and folds the whole stream before and after each append, its callers often read it once more, and the settle of a checkpoint adds length reads per deferred write, all under the lock. One full read (fgos backlog show) took 0.8 to 1.2 s at load 25. The cause of the holds over 10 s is unknown.

# Done when

1. The reads and folds of the whole record happen before the lock is taken or after it is let go; under the lock a write checks only what was appended since its read, and no write is accepted on a stale read.
2. The cause of the holds over 10 s is named with evidence and removed.
3. In 24 hours of normal use after the release that carries the change is activated, the largest heldMs of work-item-record is under 1000 (the measure of p-a3wduoh4bf).
4. A claim release whose ref was deleted on origin but whose record step failed can be completed by running the same command again by the same holder.

# Notes

Follows p-ieeze5slnl. The live measure is row p-a3wduoh4bf. The withdrawn plan plans/261224-2126-short-record-lock-holds describes a design for item 1 (a read kept from before the lock plus a check of the stream position under it) and for item 4; it was read twice by reviewers, never built.

Item 4 was found by reading Door::release: claims.delete answers claim-not-held when the ref is already gone, so the release fact is never written. It was not reproduced.

p-ln6kvsltgm (two adds at once refused lock-busy) can probably be closed by the plan that delivers this row: its test passed 20 of 20 runs on main on 2026-12-25 at load about 37.

The owner chose on 2026-12-25 to open this row instead of accepting the present hold times.

Measured on fg-server, 2026-12-29 06:31 UTC, over the 24 hours before it (.fgos/locks/work-item-record.lock.holds.jsonl): 75 holds, median 146 ms, none over 10 s, one over 1 s (fgos backlog checkpoint, 1767 ms, at 06:01 UTC). Criterion 3 is not met on this machine, by that one hold. The window spans several activated releases, not one. In the whole file since 2026-12-24: 743 holds, 106 over 1 s, 15 over 10 s, the last of those on 2026-12-27. The cause of the holds over 10 s is still not named. fg-server2 was not read.

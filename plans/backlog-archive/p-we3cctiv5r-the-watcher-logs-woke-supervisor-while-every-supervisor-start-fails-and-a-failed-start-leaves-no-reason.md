---
id: p-we3cctiv5r
title: The watcher logs woke-supervisor while every supervisor start fails, and a failed start leaves no reason
status: wontfix
statusC: dropped
priority: P2
area: supervision
workType: task
mergedInto: p-7km3tedgez
created: 2026-12-17
createdBy: supervisor:fgos-2x7r@fg-server2
---

# Why

On 2026-12-17 on fg-server2 the supervisor was down from 18:06 to 19:30 (+07) with four events waiting. Seven starts in a row (head-supervisor-forgent-2163 to 2169, the later ones about 15 minutes apart) left run directories with no file in them: no supervisor.log and no closed.json. In the same period the watcher ticks read from 18:18 to 19:31 all logged 'woke-supervisor (active)'. The only trace is one queue event, supervisor-wake-failed, whose reason is 'the supervisor could not be started'. Start 2170 worked at 19:30. Starts 2145 to 2160 (the last at 15:46 the same day) left the same empty directories, so this repeats. Nobody can tell what refuses the start, and the tick log says it succeeded.

# Done when

A supervisor start that is refused or fails records its code and cause where a later session can read it (the wake-failed event or the run directory); a tick logs woke-supervisor only when the start really placed a session; and the cause of the 2026-12-17 failures is named and fixed or has its own row.

# Notes

Cause not established. Ruled in or out: nothing yet. Candidates to check first: the disk floor runner diskFreeFloorGb 20 (free space was about 20 GiB that day, 25 GiB at 19:30) and account availability. Related: p-mxd3twqmkt (watcher tick errors carry no problem text).

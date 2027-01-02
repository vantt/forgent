---
id: p-bzguvmlc54
title: The keeper's disk step on fg-server2 takes one to three minutes, so a keeper run lasts four to five minutes
status: proposed
area: supervision
workType: bug
ceiling: plan
intent: plan
created: 2027-01-02
createdBy: lead:fgos-267p@fg-server2
---

# Why

On 2027-01-02 from about 14:55 to 15:35 the disk lap of `steps ms` in .fgos/runtime/scheduler/keep.log read 57, 60, 78, 162, 84, 193 and 127 s, and whole runs up to 337 s. Earlier the same day it was mostly 10 to 29 s. Starts, wakes and allocator decisions wait for the run. The worktree disk was 93 to 94% full and the load average about 33; the cause has not been found.

# Done when

The cause is named from a measurement, and the disk step stays under 60 s on fg-server2 under ordinary load, or no longer holds back the other steps of the run.

# Notes

Rehearsal stage 3 of plan 261226-1826 used 60 s for any keeper step as its stop limit. Related but different: p-isgymk7mgn (the trim waits behind discoveries).

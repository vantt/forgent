---
id: p-r3th6yhciw
title: Watcher tick claim sweep waits on the event-seal lock for up to 10 s per read and errs under contention
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: agent:claude-wzg5@fg-server
---

# Why

Of 72 ticks since 2026-12-22T03:20Z, 7 errored, all in the claim sweep (lock-busy waited_ms 10000 x4, git resource-busy x3) and 11 were skipped-busy because the previous tick still held the watcher lock; the timer fires every ~60 s and tick duration is not recorded.

# Done when

The claim sweep no longer blocks a tick for 10 s on contended repo locks (try once or skip the sweep this tick), the tick record carries its duration, and the error and skipped-busy share of ticks falls measurably.

# Notes

Diagnosis in plans/261222-1146-watcher-tick-errors-name-their-problem/reports/lead-261222-1146-diagnosis-and-closing.md. Do not change the watcher actions or defaultAction while plan 261219-2355 phase 2 measures wakes.

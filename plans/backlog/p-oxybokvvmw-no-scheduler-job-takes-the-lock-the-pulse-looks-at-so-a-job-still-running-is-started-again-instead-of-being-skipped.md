---
id: p-oxybokvvmw
title: No scheduler job takes the lock the pulse looks at, so a job still running is started again instead of being skipped
status: proposed
area: scheduler
workType: task
created: 2026-12-24
createdBy: planner:fgos-wjlz@fg-server2
---

# Why

docs/platform/scheduler/spec.md section 4 says a job takes scheduler-job:<name> as its first act and that a held lock makes the pulse record the run as skipped. In the code the only non-test use of job_lock is the pulse's own look at it (apps/fgos/src/wiring/scheduler.rs:222). The watcher tick and the keeper run take their own locks, watcher and keeper. So a pulse that comes while a job runs starts a second process, which gives up by itself, and the run log records a start where the spec promises skipped. Found by the readers of plan 261224-2212-message-bus-level-one on 2026-12-24.

# Done when

While a job runs, the next pulse starts no second process for it and records skipped, proven by a test with the real verbs of the detect and keep jobs; the spec and the code comment say what the code does.

# Notes

Read in code only; how often it happens on a real machine was not measured. With watcher passes over 60 seconds (p-n6navlplnv) it may happen at most pulses. Related: p-5hwg6mwj5z.

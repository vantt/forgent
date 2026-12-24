---
id: p-754tnyv3e3
title: "Trunk red under load: fgos-observe store_lock_multiprocess"
status: done
statusC: done
priority: P2
area: observe
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Trunk red seen by the coach plans 261122-2110 and 261218-1003: store_lock_multiprocess in fgos-observe fails in full crate runs on a loaded machine and passes alone (also assignment_runner and store_door once). No row owned it.

# Done when

store_lock_multiprocess passes in ten consecutive full fgos-observe runs under parallel load, with the timing cause fixed in the test or the lock, not by skipping.

# Notes

Opened at the close of plan 261218-1003-coach-transcript-read-grant.

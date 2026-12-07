---
id: p-oltzcvhioi
title: A supervisor release run and a lead release check --worktree share the one gate seat; the loser waits 30 min and fails gate-lane-busy (supervision, priority medium)
status: proposed
priority: P2
area: supervision
created: 2026-12-07
createdBy: supervisor:fgos-isz5@fg-server2
---

# Why

On 2026-12-07 release run c-3840904 (16:47-17:17Z) held the single gate seat, and the 1853 lead check c-23568 (16:45-17:15Z) failed gate-lane-busy after 1800 s, so phase 5 was parked and the lead raised help. Neither caller can see who holds the seat.

# Done when

A caller refused or waiting on the gate seat is told who holds it and when it is expected to free, and a release run does not take the seat ahead of a queued lead check; one proof covers it.

# Notes

Events 0753f9a9125d6d80 and ed95a311ddce83b7.

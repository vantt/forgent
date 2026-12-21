---
id: p-bzx55qofsm
title: Three of four supervisor wakes end nothing-admissible while every lane is full
status: proposed
priority: P2
area: supervision
parent: p-fs3fn3enlo
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-436h@fg-server2
---

# Why

The periodic review run unit-run-1796796618270-a08c25a8 (2026-12-09) counted 1,257 of 1,664 supervisor wakes in 24h (75.5%) ending nothing-admissible while leadsLive equalled maxLeads (2), and 219,282 watcher duplicate detections (about 194 per tick). Each wake costs a supervisor turn and changes nothing.

# Done when

While leadsLive is at maxLeads and no plan is admissible, the watcher does not wake the supervisor for admission alone; a measured 24h window shows nothing-admissible wakes well under half of all wakes, with lane-freed still waking within one tick.

# Notes

Review proposal, not applied: gate the admission wake on a free lane, or raise watcher.activeIntervalSec from 60s to 120s while lanes are full. Cost: up to 60s more reaction latency if interval-based.

---
id: p-koquzbgoiq
title: Path-only lands are not held by the worktree disk floor
status: proposed
priority: P2
area: land
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-h5tf@fg-server2
---

# Why

Every fgos land --paths is refused capacity-held under supervisor.diskFreeFloorGb (20 GiB), although a path land writes one direct commit and creates no worktree or build. 19 refusals 2026-12-13..17, at least 11 of them path or status lands, stalled plan status, checkpoints and reports while disk was low. Evidence: plans/reports/coach-261218-1523-learning-loop-capacity-land-window.md, Problem 1.

# Done when

A fgos land --paths under the disk floor is not refused capacity-held (or is held only by a small direct-commit floor), branch lands keep the full disk and memory floor, and a test owns both behaviours.

# Notes

Raised by the coach as coordination-help 90ccd897cd56af08. Code sites named in the report: apps/fgos/src/wiring/land.rs worker_start_hold call and packages/land/rust/src/land.rs land entry.

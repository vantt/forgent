---
id: p-vy7ovg75de
title: "fgos land <branch> does not retry when the target moves: on design-lap 2026-11-22 15:10-16:20 a…"
status: done
statusC: done
priority: P3
area: unplaced
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos land <branch> does not retry when the target moves: on design-lap 2026-11-22 15:10-16:20 a branch land (docos/citation-roles) failed land-target-changed three times and land-remote-diverged once, because main moved (supervisor reports every few minutes) while the gate ran. packages/git/rust/src/land.rs refuses stale at prepare; packages/supervision/rust/src/land.rs retries Attempt::RemoteMoved only for its own paths/head lands. A branch land needs the same start-over-from-a-fresh-fetch loop.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-55rx2ye3g4
old status: todo
kind: task
deps: none
refs: none

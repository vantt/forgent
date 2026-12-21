---
id: p-itlgrtnm4n
title: A land's ~230 fsyncs and the branch land's reset --hard candidate build cost time on every land
status: proposed
priority: P3
area: land
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1529 phase 2 traced a land: after phase 3 removed per-worktree Git spawns, about 230 fsyncs per land and the branch land building its candidate with reset --hard remain the next largest costs.

# Done when

The fsync count per land and the candidate build are measured, and either reduced with a before/after count or recorded as necessary with the reason.

# Notes

Follow-up of plan:261218-1529-land-git-timeout-traced-and-named (p-6zzm6c3fxc).

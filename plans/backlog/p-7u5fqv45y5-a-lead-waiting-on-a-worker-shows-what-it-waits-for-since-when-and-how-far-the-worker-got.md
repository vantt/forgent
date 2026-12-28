---
id: p-7u5fqv45y5
title: A lead waiting on a worker shows what it waits for, since when, and how far the worker got
status: proposed
area: session-host
workType: task
created: 2026-12-26
createdBy: agent:claude-onxd@fg-server2
---

# Why

Owner 2026-12-26, watching the trial lead of plan 261226-1015: the lead is up and its pane says nothing about what it is doing. The lead ends its turn while the worker ticket runs; the worker is headless, so working and stuck look the same from outside.

# Done when

Without asking any agent, the owner can read for a waiting head: the ticket or question it waits for, the elapsed time, and a sign of worker progress (for example files changed in its worktree). It is produced by code from recorded facts, not by an instruction asking the lead to write it.

# Notes

Candidate surfaces, not decided: the head status line the host already registers (session-rotation status-line hook), session list, dashboard. Related but different: the row about lead-turn-ended wakes that were false while a lead waited.

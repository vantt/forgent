---
id: p-nv73qllhlz
title: Main passes every check each time, and no test fails only when the machine is busy
status: proposed
area: work-item
workType: goal
goalRank: 2
strategicTheme: GA
reviewed: 2026-12-21
active: true
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

The owner asked on 2026-12-21 to split the goals A2 and C1 of the backlog review (plan 261220-1727-goal-chain-themes-and-goals) into smaller goals; this is slice A2.

# Done when

20 consecutive main commits green on the release check and GitHub CI; no test on the gate list is flaky under load for 14 days; every trunk red has a named owner.

# Notes

Goal of work type goal; the rows it serves attach through backlog set --goal with ceiling execute. Replaces the unsplit review goals A2 and C1.

---
id: p-y6vb27xlj4
title: Measure over the next 10 closed plans whether an inherited red still held a plan (plan 1502 criterion 6)
status: proposed
priority: P3
area: release
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1502 made release check name each red check's origin and answer noNewRed, so a trunk red no longer holds a plan. Criterion 6 (debt-ok) asks to confirm it over the next 10 closed plans; it can only be measured after they close.

# Done when

The closing reports of the next 10 closed plans are read and the count of plans held by an inherited red is recorded, with any case traced to its cause.

# Notes

Debt from plan:261218-1502-review-findings-and-red-origin (p-fitrhijwu5). Also consider widening the head-request fixture's 20 s settle bound: a red ticket now makes two checkouts and timed out once at load ~80.

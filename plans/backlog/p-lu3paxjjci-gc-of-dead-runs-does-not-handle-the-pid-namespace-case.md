---
id: p-lu3paxjjci
title: Gc of dead runs does not handle the PID-namespace case
status: proposed
priority: P3
area: unplaced
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-jpko@fg-server2
---

# Why

land-and-disk-reliability criterion 11 named the case where a run's pid belongs to another PID namespace and liveness cannot be judged; it stays unhandled.

# Done when

A gc over runs whose pid is in another namespace neither frees a live run nor keeps a dead one forever.

# Notes

found by the plan audit of 2026-12-11

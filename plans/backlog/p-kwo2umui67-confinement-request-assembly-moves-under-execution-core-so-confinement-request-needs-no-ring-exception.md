---
id: p-kwo2umui67
title: Confinement request assembly moves under execution-core, so confinement/request/ needs no ring exception
status: proposed
priority: P3
area: agent-confinement
workType: task
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-0042 gave packages/execution/engine/src/confinement/request/ an orchestration-ring dispatcher exception: those files build the request of one run from accounts and transport, which is dispatch work, and execution-core already lists confinement request assembly among what it owns. Nothing in cleanup/, driver/ or policy/ imports request/.

# Done when

The request assembly files are owned by execution-core (path or move), the exceptions line is removed, and authority check --all stays at zero.

# Notes

Opened by plan 261218-0042-authority-violations-to-zero, whose exceptions lines name this row as the one that removes them.

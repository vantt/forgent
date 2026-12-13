---
id: p-fgu5n3oct4
title: An unreachable project path is counted as gone
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-11
createdBy: agent:claude-jpko@fg-server2
---

# Why

From stabilize-install-and-other-projects: a project path that cannot be read (permission, unmounted) is treated as a removed project.

# Done when

An unreadable path is reported as unreachable and never as gone.

# Notes

found by the plan audit of 2026-12-11

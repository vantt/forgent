---
id: p-nn3g6o2jiq
title: Periodic review brief reads fgos supervisor records instead of the event stream
status: done
statusC: done
priority: P3
area: supervision
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

OSP phase 8 added the records read port (fgos supervisor records --json); the periodic review brief still reads the event stream directly. See plans/261125-1125-orchestration-skeleton-players/reports/lead-261218-1323-closing-report.md.

# Done when

The review brief reads its records through fgos supervisor records --json and no longer parses the stream itself.

# Notes

Opened at the close of plan 261125-1125-orchestration-skeleton-players.

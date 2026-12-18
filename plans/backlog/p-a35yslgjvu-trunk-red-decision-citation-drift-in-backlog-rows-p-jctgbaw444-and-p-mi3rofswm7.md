---
id: p-a35yslgjvu
title: "Trunk red: decision citation drift in backlog rows p-jctgbaw444 and p-mi3rofswm7"
status: proposed
priority: P2
area: governance
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

node scripts/check-decision-citation-drift.mjs and test/scripts/check-decision-citation-drift.test.mjs fail on origin/main with 15 findings, all in the row files of p-jctgbaw444 and p-mi3rofswm7. Seen by plans 261218-0042 and 261125-1125.

# Done when

The two row files cite decisions in the checked form and the drift check is green on main.

# Notes

Opened at the close of plan 261125-1125-orchestration-skeleton-players.

---
id: p-a35yslgjvu
title: "Trunk red: decision citation drift in backlog rows p-jctgbaw444 and p-mi3rofswm7"
status: wontfix
statusC: dropped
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

Reported 2026-12-18 by the lead of plan 261217-2007-macos-git-wal-port (help event f25c4bc913d1fc07): plans/backlog/p-cxqcfeuzog-*.md line 14 cites D-ADR0096 (the Iron Law refusal leaves the land) with no gloss; on main since 66e6a0e080. The same check also fails in release ticket c-3778282-1797600522381.

---
id: p-z3r3dihh45
title: fgos config explain shows the effective value of a key
status: proposed
priority: P3
area: config
workType: task
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Found by plan 261218-1003 (named follow-up 2 in plans/261218-1003-coach-transcript-read-grant/reports/lead-261218-1132-closing-report.md): config explain names the winning layer but not the value, so the coach curation procedure reads the layer file itself to learn coach.maxTranscriptsPerRun; inside a sandbox that file may be unreadable and the coach falls back to the standard. Friction class config-explain-no-effective-value.

# Done when

fgos config explain <key> --json carries the effective value, and the coach curation procedure reads it from there.

# Notes

Opened at the close of plan 261218-1003-coach-transcript-read-grant.

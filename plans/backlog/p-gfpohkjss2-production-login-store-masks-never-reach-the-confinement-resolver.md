---
id: p-gfpohkjss2
title: Production login-store masks never reach the confinement resolver
status: proposed
priority: P2
area: agent-confinement
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Found by plan 261218-1003 (named follow-up 1 in plans/261218-1003-coach-transcript-read-grant/reports/lead-261218-1132-closing-report.md): production launches never feed the {loginStore} masks into the confinement resolver input, and confinementRoots sits under context in the request while the resolver reads it at the top level. Phase 1 worked around it by reading the account inventory itself.

# Done when

A production head launch hands its login-store masks and confinementRoots to the resolver where it reads them, proven by a launch test, and the project-transcripts grant uses that path instead of its own inventory read.

# Notes

Opened at the close of plan 261218-1003-coach-transcript-read-grant.

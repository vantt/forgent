---
id: p-lavb757dgw
title: Run the live proof that a planner binds to a backlog row once a release carries claim-planner --row
status: proposed
priority: P2
area: supervision
goal: p-zo3fzdvn5e
ceiling: execute
created: 2026-12-06
createdBy: secretary:fgos-rcm2@fg-server2
---

# Why

The plan that binds a planner to a backlog row landed (62c6635e1a) and was proven by tests only. The active release predates it, so a lead may not start a planner. Source: plans/261205-2203-planner-binds-to-backlog-row/reports/lead-261206-0821-closing.md, event 7952440ddfae40f4. Requested by the lead of that plan through the supervisor.

# Done when

After a release that includes 62c6635e1a, the supervisor runs fgos session start planner --name p-<id> on a proposed row that has a Done when heading, sees # Task with the row path, sees planner and host on the row on origin, stops the planner, and records the result under plans/261205-2203-planner-binds-to-backlog-row/reports/.

# Notes

Opened at the supervisor's request, 2026-12-06.

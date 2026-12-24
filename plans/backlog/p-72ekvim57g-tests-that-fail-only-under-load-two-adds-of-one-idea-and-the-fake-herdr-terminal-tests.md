---
id: p-72ekvim57g
title: "Tests that fail only under load: two adds of one idea, and the fake herdr terminal tests"
status: proposed
area: verification
workType: task
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

backlog_add gets lock-busy instead of near-duplicate; supervise_terminal_fake_herdr times out under load.

# Done when

Both groups pass repeatedly on a loaded machine without weakening what they assert.

# Notes

From plans/261223-1413-rule-homes-and-workflow-entry-point/reports/closing-report.md

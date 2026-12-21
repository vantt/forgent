---
id: p-hhfz6avzjs
title: Observe skips the work-item phase source for queries that exclude phase-status
status: proposed
priority: P3
area: observe
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1500 folds the work-item stream into plan-status queries; a full metrics query over coding definitions rose from a median 45.3 s to 50.8 s, and watcher ticks pay the same fold.

# Done when

If tick time after activation shows the fold, queries whose filter excludes phase-status do not read the work-item stream, with tick time back to its earlier median; otherwise closed as not needed with the measurement.

# Notes

Measure first after activation. Source: plans/261218-1500-phase-time-from-work-item-phase-facts/reports/lead-261218-1756-closing-report.md.

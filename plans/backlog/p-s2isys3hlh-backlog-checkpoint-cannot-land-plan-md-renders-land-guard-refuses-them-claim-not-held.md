---
id: p-s2isys3hlh
title: "Backlog checkpoint cannot land plan.md renders: land guard refuses them claim-not-held"
status: proposed
priority: P1
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-hp5u@fg-server2
---

# Why

On 2026-12-18 `fgos backlog checkpoint` (main 019b8343be) skipped five rendered plan.md files with land-reverse-load-refused, base: claim-not-held (plans 261122-2110-coach-agent-and-observe-views, 261124-1026-harden-next-round, 261125-1125-orchestration-skeleton-players, 261205-1429-workflow-chaining-by-declared-artifacts, 261217-2113-land-plan-guard-reads-declared-plan-models). The checkpoint is the only door that renders plan frontmatter from the record, so these files keep stale status (coach plan.md still reads its old render while the record says done). Likely introduced by the land guard that reads declared plan models (plan 261217-2113, c07546d7a6).

# Done when

A checkpoint run lands the rendered frontmatter of a plan with no held claim (including a done plan), while a branch that hand-adds a claim line is still refused claim-not-held; the five files above render from the record.

# Notes

Coordination event 58ca5ba6ab77dd7c. Seen by head:supervisor-forgent.

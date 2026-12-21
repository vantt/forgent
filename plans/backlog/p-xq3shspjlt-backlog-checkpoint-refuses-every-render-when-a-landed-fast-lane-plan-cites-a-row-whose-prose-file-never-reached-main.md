---
id: p-xq3shspjlt
title: Backlog checkpoint refuses every render when a landed fast-lane plan cites a row whose prose file never reached main
status: proposed
priority: P1
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-20
createdBy: supervisor:fgos-mtzw@fg-server2
---

# Why

fgos supervisor fast-lane landed plans 261220-1407-fast-p-uixkfzbquh (b9abfdedb1) and 261220-1408-fast-p-stne6udwdg (693fd51ee8) whose source rows p-uixkfzbquh and p-stne6udwdg have no plans/backlog file on main. fgos backlog checkpoint now refuses checkpoint-row-invalid (unknown-source) for every caller, so no fact is rendered, and fgos session start planner --name p-stne6udwdg refuses row-not-found, so a fast-lane escalation cannot reach the planner route. Friction rnd:708c9137ecedf19c9bb2ce9db608e13c.

# Done when

A fast-lane plan never lands on main citing a row whose prose file is not on main (the door lands both, or checkpoint renders pending rows before it validates plan sources), and fgos backlog checkpoint succeeds on the current main with rows p-uixkfzbquh and p-stne6udwdg rendered.

# Notes

Seen by the supervisor wake of 2026-12-20 while routing the fast-lane-escalated event of p-stne6udwdg to a planner. The escalated lead also named a worktree forgent-worktrees/261220-1408-fast-p-stne6udwdg-plan with dispositions.md and slices.json; it is no longer registered and had no commits, so that settled fix is lost and the planner starts from the row.

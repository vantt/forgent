---
id: p-23sgjfdke6
title: Seats are often cut off mid-way and their output is truncated, so work stops before it is done
status: proposed
priority: P1
area: execution-core
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-20
createdBy: shaper:fgos-e4me@fg-server
---

# Why

Owner 2026-12-20 (ds-paus4buons round 19, goal seat and account lifecycle stable, facet run to completion): seats are often cut mid-way and their output is truncated. No open backlog row and no friction class covers truncated or cut-off seat output (scan of open rows and fgos friction classes, 2026-12-20); only execution-timeout exists.

# Done when

Each place where seat output is cut is named with its cause (CLI output cap, context or token limit, transport or reply size, timeout, kill), a truncated result is recorded as truncated instead of read as complete, and no seat run of one live week ends truncated or cut without a named cause and a retry or park.

# Notes

Where the owner sees it is still to be named (worker run results, head panes, session read, agent claim summaries). Related: p-hiuuaescu3, p-7svdtjfsij, friction class execution-timeout.

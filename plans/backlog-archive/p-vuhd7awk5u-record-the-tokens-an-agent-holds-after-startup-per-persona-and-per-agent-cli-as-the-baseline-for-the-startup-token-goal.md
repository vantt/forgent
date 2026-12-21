---
id: p-vuhd7awk5u
title: Record the tokens an agent holds after startup, per persona and per agent CLI, as the baseline for the startup-token goal
status: wontfix
statusC: dropped
area: instructions
workType: task
goal: p-y7lompzyli
created: 2026-12-21
createdBy: agent:claude-zvs2@fg-server
---

# Why

Goal p-y7lompzyli needs a number before any cut: no record of first-turn input tokens exists today, so a reduction cannot be shown or budgeted. Always-loaded instructions, the skill catalog, tool schemas and session-start hook output are all counted by the provider on the first turn.

# Done when

A declared metric kind records, for each persona (secretary, supervisor, lead, shaper, planner, worker, plain session) and each agent CLI in use, the first-turn input tokens with cached and uncached shown apart, plus a breakdown by source (instructions, skill catalog, tool schemas, hook output). One baseline report in plans/reports names the numbers and proposes the per-persona budget for the owner to approve.

# Notes

Step 1 of goal p-y7lompzyli. Use fgos metrics record through the declared-kind door; the existing kinds fgos.watcher.tick and fgos.seat.wait show that a declared kind without a writer stays no-source, so ship the writer with the declaration.

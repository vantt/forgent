---
id: p-r6jn7tmawe
title: Declare a startup-token metric kind with a writer that logs each agent session's first-turn input tokens by persona, agent CLI and source
status: done
statusC: done
area: agent-start-context
workType: task
goal: p-y7lompzyli
created: 2026-12-21
createdBy: agent:claude-zvs2@fg-server
---

# Why

Goal p-y7lompzyli cannot cut or budget startup tokens without a number. No kind records first-turn input tokens today. A kind declared without a writer stays no-source, as fgos.watcher.tick and fgos.seat.wait do, so the declaration and its writer ship together.

# Done when

A declared kind records, once per session start, the provider's first-turn input tokens (cached and uncached apart) with persona and agent CLI, plus a breakdown by source: instructions, skill catalog, tool schemas, hook output. The writer runs on session start without delaying it, and a failed write never stops the session. fgos metrics query returns rows per persona and CLI after a real start. One baseline report in plans/reports names the numbers and proposes the per-persona budget for the owner to approve.

# Notes

Step 1 of goal p-y7lompzyli. Owning component: agent-start-context (fgos coding authority locate).

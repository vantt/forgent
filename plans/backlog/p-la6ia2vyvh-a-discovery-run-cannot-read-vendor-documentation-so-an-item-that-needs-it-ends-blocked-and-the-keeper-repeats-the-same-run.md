---
id: p-la6ia2vyvh
title: A discovery run cannot read vendor documentation, so an item that needs it ends blocked and the keeper repeats the same run
status: proposed
area: runner
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-t5um@fg-server
---

# Why

On 2026-12-24 on fg-server two discovery runs of p-6tmbvyt2zx (unit-run-1798131874710-a630fe97 and unit-run-1798132163898-5d14fbce, same case wf-run-1798131874008-eec577e9) ended blocked for the same cause within five minutes. Both workers reported that web search and web fetch were refused, so they could not read what codex and agy accept as SessionStart hook output. The second run repeated the repository research of the first and added no verdict. The item stays uncleared, each run spends an agent seat, and each one wakes the supervisor.

# Done when

A discovery run whose task spec asks for vendor documentation can read it, or a blocked discovery whose blocker names missing web access is not repeated unchanged and is routed to a step that has that access. A test covers the chosen behaviour.

# Notes

Supervision events 37e4815e686fd200 and e29d1629d12f5305. The refusal is the workers' own report; the seat's tool grant was not inspected. Granting web access to the seat widens a trust boundary, so that option is the owner's.

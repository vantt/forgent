---
id: p-by7livlrl6
title: Startup-token metric covers the agent CLIs beyond Claude (Codex, omp, pi, agy), one transcript reader each, on the shape settled for Claude
status: proposed
area: agent-start-context
workType: task
dependsOn:
  - p-r6jn7tmawe
created: 2026-12-21
createdBy: shaper:fgos-lvdr@fg-server
---

# Why

Discussion ds-43hlqp2ymv settles the first-turn startup-token measure for Claude Code only; the owner chose on 2026-12-21 to make it work on Claude first and let the other CLIs follow from it. Goal p-y7lompzyli Done-when (1) still asks for the measure per agent CLI.

# Done when

Each of Codex, omp, pi and agy either has a transcript reader that serves the same first-turn kind as Claude, with a baseline row, or is recorded as not used and answers unmeasured: no-source.

# Notes

Wait until the Claude projection from ds-43hlqp2ymv is on main; reuse its kind and query definition unchanged.

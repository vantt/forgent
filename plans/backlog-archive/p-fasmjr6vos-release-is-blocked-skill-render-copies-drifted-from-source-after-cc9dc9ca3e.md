---
id: p-fasmjr6vos
title: "Release is blocked: skill render copies drifted from source after cc9dc9ca3e"
status: done
statusC: done
priority: P1
area: coding
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-py7n@fg-server2
---

# Why

Release ticket c-3769979-1797833511474 answered checks-failed. Three node checks fail on skill render drift: .agents/skills and plugins/fgOS/skills no longer match the source, and the staged projection test fails. cc9dc9ca3e edited the planner skill source and its plugin copy by hand without npm run build:skills.

# Done when

npm run build:skills output is landed, the three drift checks pass, and fgos release run reaches released or nothing-new.

# Notes

Supervisor help event 2c2dd0749f34d272. Report plans/reports/supervisor-261221-1319-wake-release-skill-drift.md.

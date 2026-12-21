---
id: p-isniqw4imo
title: Rebuild skill renders after cc9dc9ca3e so the release check is green
status: proposed
area: skills
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-exd6@fg-server
---

# Why

Release ticket c-106971-1797834364692 answered checks-failed: 3 node tests fail on skill render drift (.agents/skills vs source, plugins/fgOS/skills mirror, staged projection in a linked worktree). cc9dc9ca3e edited domains/coding/skills/fgos-coding-planning/SKILL.md and hand-edited the plugins mirror without npm run build:skills; every release is held until the renders match.

# Done when

npm run build:skills output is landed on main and the three render-drift node tests pass; fgos release run no longer answers checks-failed for render drift.

# Notes

The main checkout holds an uncommitted .agents/skills/fgos-coding-planning/SKILL.md that looks like the correct render; a dirty tracked file in main refuses a land that writes the same path, so the lead regenerates in its worktree and the main copy is restored or matched at land. Raised by supervisor event 0ef9009dc853e23c.

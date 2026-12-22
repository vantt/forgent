---
id: p-aho4qjp3fl
title: The regenerate chain run in a linked worktree drops the Outside tools section from AGENTS.md
status: done
statusC: done
priority: P2
area: agent-context-engine
workType: task
discoveredFrom: p-yncm5wec4t
created: 2026-12-16
createdBy: lead:fgos-hxkd@fg-server2
---

# Why

Confined workers now run land.regenerate.run in their linked worktree. fgos worktree create strips .fgos/instructions/outside/ there (tracked, but skip-worktree), so the render finds no held outside text and removes the whole Outside tools section (9 lines) from AGENTS.md. git status shows nothing missing, and the runner commits the loss because AGENTS.md is in the plan footprint. Seen in commit 38d163f3ae (unit-run-1797389912433-294c2a4b); undone by hand in 7198d6bb8a.

# Done when

npm run build:skills and fgos authority render in a fresh linked worktree of main leave AGENTS.md byte-equal to main's, because the outside text is read from the same place as in the main checkout; or the render refuses by name when the held text is absent. One test covers a worktree whose .fgos was stripped.

# Notes

Found while closing plans/261213-0816-fast-lane-and-unblocking. The sibling defect, the authority model directory, was fixed there in apps/fgos/src/wiring/authority_model_dir.rs.

---
id: p-tcoqmfrcsw
title: git-addon-stage test helper builds into the shared default Cargo target when no per-worktree target is set
status: proposed
priority: P3
area: coding
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-aiwa@fg-server
---

# Why

During plan 261218-2353 phase 9 a test run in a linked worktree inherited the session default CARGO_TARGET_DIR, and scripts/lib/git-addon-stage.mjs started cargo build -p fgos -p fgos-coding in the machine-wide shared target, which belongs to other sessions. It only added build output, but a test should not write into a build folder it does not own.

# Done when

The helper builds only into a target directory owned by the caller's worktree or refuses with a message naming the variable to set, and a test proves it.

# Notes

Found by the phase 9 implementer; no damage observed.

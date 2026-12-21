---
id: p-y73mdm6bb5
title: fgos watcher tune takes --dir like every other verb, so a caller outside the project root can tune the watcher
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261220-1401 phase 09 found that `fgos watcher tune` has no --dir, so a lead or supervisor in another worktree cannot name the project it tunes, while the phase text told them to use it. Owner answered A on 2026-12-21: add the flag, not a hand-edit instruction.

# Done when

`fgos watcher tune <definition> --dir <root>` arms, disarms or changes a threshold in that project's config and records the coordination act there; one owning test covers it; the command manifest, routes and the watcher README name the flag; a changelog fragment exists.

# Notes

Owner decision 2026-12-21 (A). Every verb already takes --dir <root> by default from the current directory; follow how backlog or session verbs resolve it, reuse that, add no new resolver.

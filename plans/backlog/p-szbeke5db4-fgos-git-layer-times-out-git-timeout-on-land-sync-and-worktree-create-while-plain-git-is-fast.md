---
id: p-szbeke5db4
title: fgos git layer times out (git-timeout) on land sync and worktree create while plain git is fast
status: todo
statusC: in-flight
priority: P1
area: git
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-demf@fg-server
---

# Why

fgos land and fgos worktree create answer git-timeout repeatedly (9 friction records of class git-timeout since 2026-12-13). On 2026-12-15 fgos land of a one-commit branch ran 8 min and failed at "fast-forward main: git-timeout" (sync 54484 ms) while plain git status in the same checkout took 0.1 s; a retry passed sync. fgos worktree create --branch answered "git-timeout: the worktree operation was refused; no checkout state changed" although the worktree and branch had been created. An earlier friction ties it to the git journal scan (~124k entries, land tail journal-scan ~43 s). Every land waits or fails on it, so fixes cannot reach main.

# Done when

Land sync and worktree create finish well inside their timeout on this repository (measured, with the journal size noted); the cause is named; a git-timeout refusal states truthfully whether checkout state changed.

# Notes

Evidence: fgos friction rank, class git-timeout; friction records from session run:land-fix-row-search-foreign-vault and run:worktree-create on 2026-12-15.

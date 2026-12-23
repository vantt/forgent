---
id: p-7li57ys6fm
title: session finish and worktree remove judge "delivered" by two rules
status: proposed
area: git
workType: task
created: 2026-12-23
createdBy: agent:claude-z3j3@fg-server2
---

# Why

finish counts an ancestor or an equal patch as in trunk, worktree remove also accepts an equal tree, so a squash land is reported outstanding by finish.

# Done when

Both use one public proof of the git component.

# Notes

Found while adding session finish.

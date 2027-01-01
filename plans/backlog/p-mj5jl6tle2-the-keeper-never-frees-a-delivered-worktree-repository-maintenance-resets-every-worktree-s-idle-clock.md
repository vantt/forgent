---
id: p-mj5jl6tle2
title: "The keeper never frees a delivered worktree: repository maintenance resets every worktree's idle clock"
status: proposed
area: supervision
workType: bug
created: 2027-01-01
createdBy: agent:claude-h3l2@fg-server2
---

# Why

The keeper's last-activity reading included the registration directory, which a reflog rewrite or an index lock changes in every worktree, so no delivered worktree reached cleanup.ttlDays, the removal door was never asked and cleanup-kept.json named none of them.

# Done when

Repository maintenance and a status read leave a worktree's idle clock unchanged, staging still resets it, and after the release is activated the keeper removes delivered clean idle worktrees and lists the refused ones.

# Notes

Fix on branch fix/keeper-idle-clock. Open for the owner: removal refuses worktree-worker-state-preserved where the compiled .fgos/instructions/effective/rules.json was regenerated inside the worktree.

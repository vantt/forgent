---
id: p-76uj4dclxr
title: Delivered worktrees are kept for ever because the generated effective rules file differs from the index
status: proposed
area: supervision
workType: bug
created: 2027-01-01
createdBy: agent:claude-h3l2@fg-server2
---

# Why

13 delivered worktrees with no other change differ from git only in .fgos/instructions/effective/rules.json (one also in .fgos/config.yaml), so the removal door answers worker-state-preserved.

# Done when

Generating instructions leaves a linked worktree equal to its index, or the owner changes the door rule.

# Notes

Found 2027-01-01. The door rule (refuse on any byte difference) was left unchanged.

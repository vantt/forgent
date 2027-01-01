---
id: p-yoi5dwfzgg
title: Removing a worktree loses commits that only its own reflog holds
status: proposed
area: git
workType: bug
created: 2027-01-01
createdBy: agent:claude-h3l2@fg-server2
---

# Why

A commit made on a detached HEAD and then left by checking out the branch has no ref or reflog entry after the worktree is removed, and the keeper now removes idle worktrees unattended.

# Done when

The removal door keeps such a worktree or saves the commits, with a test.

# Notes

Found by review 2027-01-01; confirmed with plain git worktree remove.

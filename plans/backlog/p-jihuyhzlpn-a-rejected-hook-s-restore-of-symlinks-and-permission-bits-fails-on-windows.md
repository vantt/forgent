---
id: p-jihuyhzlpn
title: A rejected hook's restore of symlinks and permission bits fails on Windows
status: proposed
priority: P2
area: git
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

After a pre-commit hook rejects a ScopedCommit, the port restores the producer's work tree. On windows-latest the case that moves a file, replaces a file by a symlink and changes a mode ends in commit-worktree-restore-required instead of commit-rejected, so the restore of symlinks or modes cannot complete there. Found when hooks started to run on Windows (the repository's hook directory was read wrongly before).

# Done when

test/git/scoped-commit.test.mjs 'rejecting hook restores a producer move, binary bytes, modes, symlinks and the index' passes on windows-latest without the gap, or the restore's Windows behaviour for symlinks and modes is stated in the Git spec and the test split by what Windows can hold.

# Notes

Measured on scratch run 50673322835. Not separated: symlink creation or restore, or the mode restore, which has no Windows meaning.

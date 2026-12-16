---
id: p-ipwtb5tbz7
title: A blocked --sync run leaves a Sync operation that no recovery verb settles
status: proposed
priority: P2
area: git
workType: task
created: 2026-12-16
createdBy: supervisor:fgos-vdhd@fg-server2
---

# Why

When a worker of a --sync run ends blocked with its merge still conflicted, the Sync chain stays pending and every new --sync run in that worktree is refused resource-recovery-required. fgos git recover answers that nothing is interrupted, because it covers only Land, ScopedCommit and remote transfers, and a resume does not rerun a blocked worker. Seen 2026-12-16 on operation 91192225-0199-413d-8263-284de77dd6b9 (unit-run-1797391223439-9a981296): the lead of 261210-1810-semantic-search-space stopped and waited for the supervisor. A second Sync, 37b5bc59-dbea-4144-82df-ba7bbda5959c, has been pending since 2026-12-01 after git-wal-corrupt.

# Done when

A lead whose --sync run ended blocked can clear the open merge and start a new --sync run through one named fgos verb or one named step in the refusal text, with a test that covers a blocked conflicted Sync; and fgos git recover names a pending Sync it does not settle instead of answering that nothing is interrupted.

# Notes

Route read in the code, not tested when this row was written: git merge --abort in the worktree, then fgos run --resume of the blocked run, whose inspection records conflict-aborted, then a new run. Code: packages/git/rust/src/sync.rs continue_sync_scoped, packages/git/rust/src/incidents.rs recover_git_operations, packages/execution/engine/src/unit_run/run.rs assert_sync_resumable.

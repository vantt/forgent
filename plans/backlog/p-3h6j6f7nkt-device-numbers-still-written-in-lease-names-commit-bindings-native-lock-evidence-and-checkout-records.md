---
id: p-3h6j6f7nkt
title: Device numbers still written in lease names, commit bindings, native lock evidence and checkout records
status: proposed
area: platform
workType: task
discoveredFrom: p-nbczrxpzlt
created: 2026-12-22
createdBy: planner:fgos-q3sv@fg-server2
---

# Why

Plan 261223-0017-reboot-keeps-repository-identity makes the repository and store identity independent of the Linux device number. Four other writers still persist one: the dispatch-cwd lease name (cwd_dev_ino in packages/holder-lock/rust/src/fence.rs), which also names the checkout resource of every scoped-commit and sync chain; the lock-file binding of those chains (binding in packages/git/rust/src/scoped_commit.rs, compared again in inspect.rs); the native lock evidence (NativeLockArtifact.device in packages/git/rust/src/native_lock.rs); and the checkout record (identity.dev in packages/execution/checkout/src/record.rs). After a reboot that renumbers the disk, a commit interrupted by the reboot is closed as another checkout's, main-checkout commits not yet pushed are no longer recognised as the checkout's own, a leftover native lock of a dead writer is kept for a hand repair instead of being quarantined, and a prepared worktree reads as unrecorded.

# Done when

After a simulated change of the device number, an interrupted commit is recovered, a finished main-checkout commit is still recognised as the checkout's own, a dead writer's native lock is quarantined, and a prepared worktree still reads its record; a directory with another inode is still refused in each case.

# Notes

Found by reading the code while planning, not reproduced. The lease name is a lock-registry key, so every release that runs at the same time must agree on it.

---
id: p-nbczrxpzlt
title: A reboot that renumbers the root disk locks the event store and the git journal
status: done
statusC: done
area: platform
workType: task
ceiling: execute
created: 2026-12-22
createdBy: agent:claude-ybfe@fg-server2
---

# Why

On 2026-12-22 a machine reset swapped the NVMe device numbers. The event store identity (store.json commonDirDevIno) and every git journal record (repo_identity) hold st_dev:inode, so queue, questions, plan facts refused EventStoreStoreMoved and land and backlog checkpoint refused git-wal-unreadable, although the clone never moved.

# Done when

Repository and store identity survive a reboot that renumbers block devices on Linux, records written before the change stay readable, a copied clone is still refused, and there is a door that reports and repairs the mismatch.

# Notes

packages/event-store/rust/src/identity.rs dev_ino; packages/git/rust/src/wal.rs repository_identity; packages/git/rust/src/worktree.rs uses the same shape. macOS already uses a volume UUID. Seen three numbers across boots (66306, 66307, 66308). 2026-12-23: owner chose to set the git journal aside (git common dir fgos/git.before-devino-*) and to rewrite commonDirDevIno by script .fgos/runtime/tmp/reopen-journal-261223.sh; the next renumbering locks both again.

---
id: p-c5zver4yft
title: One shared leaf for euid and dirfd syscalls (geteuid, unlinkat) instead of per-crate unsafe copies
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Found 2026-10-22 by lane MAIL: geteuid and/or unlinkat are called through their own unsafe libc blocks in run-supervisor (gate/unix.rs), secrets (file_source.rs), holder-lock (route.rs), git (wal.rs, worktree.rs, node-addon single_load.rs) and now mailbox store (record/sys.rs). Design principle 2: shared primitives live in the lowest layer that needs them. Candidate owner: HARDEN (low-layer API consolidation) or the process/durable-file leaf. Mailbox will move to the shared leaf when it exists.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1lx
old status: todo
kind: chore
deps: none
refs: none

---
id: p-xilzvlzqam
title: A land kept with operation-id-conflict stays retained forever because only its own writer may free it
status: proposed
area: git
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-rchy@fg-server
---

# Why

After a successful land the cleanup can answer land-cleanup-deferred: operation-id-conflict and keep the operation. On 2026-12-22 at 22:08 fgos git status listed 20 retained lands on fg-server, the oldest from 2026-12-19. None of the 20 candidate worktrees exists any more, but their pins under refs/fgos/git-operations stay. fgos git recover from another session frees none of them. Each such land also raises a help request that the supervisor cannot resolve.

# Done when

A finished land whose candidate worktree is gone and whose writer has ended is freed, with its pins, by one existing Git verb run from another session, and a land that ends this way no longer asks the supervisor for help. A land that is still running or whose writer is alive is never freed.

# Notes

Seen on land-2223220-1797951679835835561-1. docs/platform/git/spec.md, entry of 2026-11-19 on git recover, names the missing dead-writer path. Why the cleanup meets operation-id-conflict was not investigated.

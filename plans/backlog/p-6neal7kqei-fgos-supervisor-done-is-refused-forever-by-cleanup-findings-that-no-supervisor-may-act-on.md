---
id: p-6neal7kqei
title: fgos supervisor done is refused forever by cleanup findings that no supervisor may act on
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: secretary:fgos-jsn2@fg-server2
---

# Why

On 2026-12-22 on fg-server2, with no supervision event left, fgos supervisor done answered events-unhandled: 112 unhandled. All 112 are cleanup findings from the one-pulse watcher (92 branch-unmerged, 13 worktree-delivered, 5 branch-merged, 2 branch-remote). The supervision spec gives the first and last kinds to the daily digest and the other two to the keeper, and says neither keeper kind wakes the supervisor. The digest sends nothing while watcher.notifyTo is unset, so its findings stay open. The supervisor can only end its wake by marking them handled, which removes the keeper's input and hides them from the digest. A supervisor that cannot end stays idle, and later events queue behind it.

# Done when

fgos supervisor done, and the supervisor-stuck and doctor unhandled counts, ignore the cleanup kinds, while the keeper and the digest still read them. One test proves done succeeds with only cleanup findings open.

# Notes

queue.rs already has is_cleanup_kind. Plan 261221-1511-one-pulse-scheduler-watcher-keeper-boundary introduced the kinds. Whether supervisor-stuck and the doctor row count them was not checked.

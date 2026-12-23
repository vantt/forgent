---
id: p-lexwvbfons
title: A landed plan's worktree is removed while its closing gate ticket still queues, so the gate fails without running a test
status: proposed
area: session-host
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-zlrs@fg-server
---

# Why

Twice on 2026-12-23 on fg-server a queued fgos release check reached the gate seat and ended check-checkout-failed because the worktree it names was gone: c-3090-1798004312339 (plan 261219-2355, after 87 minutes in the queue) and c-665983-1798008588733 (plan 261222-1138, whose land removed the worktree). No test ran, so the wait gave no evidence and the first plan queued again from the back. The branch-merged event also tells the supervisor to run worktree remove for a branch whose gate is still queued.

# Done when

A queued or running release check no longer depends on a worktree that can be removed under it: either the ticket pins the commit when it is filed and checks that commit, or worktree removal refuses while a live ticket names the worktree and names the ticket. A test proves the chosen behaviour with a worktree removed while the ticket queues.

# Notes

Events eecdf0725e23ff47 and 9cdbf3ab655fb5d9. Which caller removed the 261219-2355 worktree is not established. Code: packages/session-host/rust/src/release.rs (check-checkout-failed).

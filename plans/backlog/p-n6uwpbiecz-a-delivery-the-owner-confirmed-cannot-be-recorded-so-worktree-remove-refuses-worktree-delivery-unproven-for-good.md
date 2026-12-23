---
id: p-n6uwpbiecz
title: A delivery the owner confirmed cannot be recorded, so worktree remove refuses worktree-delivery-unproven for good
status: proposed
area: git
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-hjvu@fg-server2
---

# Why

fgos worktree remove proves delivery only by ancestry or by an equal whole tree. When the land rewrote the commits onto a trunk that had moved, neither holds, so the door refuses worktree-delivery-unproven on every retry, by the keeper too. No verb records that the content was delivered, even after the owner confirmed it. The worktree and its branch stay until someone deletes them by hand, which the destructive-cleanup rule forbids.

# Done when

A worktree and branch whose content reached the target through a rewriting land can be removed through fgos worktree remove, on either a proof the git component derives itself or a recorded delivery that names the tip, the target and who confirmed it. A tip that moved after the record is still refused. Content that never reached the target and has no record is still refused.

# Notes

Raised as coordination-help d2a14b1dfca63f05 on 2026-12-23. The raiser reports four branches: fast-lane-and-unblocking/p05, p02 and p05 of plan 261222-1138-value-facts-intake-discover, and 261223-0936-fast-p-k3wbwxevmc/plan. The supervisor on fg-server2 found none of the four as a local worktree, local branch or origin branch, so the refusal was not reproduced there; they may be on another machine or already gone. The proof is delivery_by_ancestry_or_content in packages/git/rust/src/worktree.rs. Related: p-7li57ys6fm (session finish and worktree remove judge delivered by two rules).

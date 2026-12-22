---
id: p-iifb3fv5p3
title: The cleanup detector offers a running plan's untouched branch and worktree for deletion as delivered
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-w6jz@fg-server2
---

# Why

A plan branch with no commits of its own has a tip that is an ancestor of trunk, so git_findings in apps/fgos/src/wiring/supervision/cleanup.rs calls it delivered. The unmerged-branch and abandoned-worktree paths skip names held by a claim or an unfinished plan (is_held); the branch-merged and worktree-delivered paths do not. On 2026-12-22 on fg-server2, the running P0 plan 261223-0017-reboot-keeps-repository-identity waited over four hours on owner question q-4jjph6cn4p. Its branch was raised as branch-merged (event 9ff888e980612c50) with a delete command, and the worktree its question calls ready was no longer registered. The keeper removing that worktree as delivered fits the code, but no log confirming it was found. No commit was lost, but the lead must recreate the worktree, and the supervisor was given a delete command for a branch in use.

# Done when

No branch-merged or worktree-delivered finding is raised for a branch or worktree held by a claim or by a plan that is not done or withdrawn. The finding is raised once the plan is done and its tip is in trunk. One test covers a held branch and a held worktree with no commits of their own.

# Notes

held_names and is_held already exist in the same file; extend their use, add no new mechanism. Related: p-6neal7kqei, which covers cleanup findings blocking supervisor done.

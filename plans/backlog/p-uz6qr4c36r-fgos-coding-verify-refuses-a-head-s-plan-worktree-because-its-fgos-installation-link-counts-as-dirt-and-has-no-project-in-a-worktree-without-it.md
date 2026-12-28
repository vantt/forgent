---
id: p-uz6qr4c36r
title: fgos coding verify refuses a head's plan worktree because its .fgos/installation link counts as dirt, and has no project in a worktree without it
status: proposed
area: coding
workType: task
discoveredFrom: p-w3ix3kxwki
created: 2026-12-26
createdBy: lead:fgos-qm3r@fg-server
---

# Why

On 2026-12-26 the lead of plan 261226-1303-lock-refusal-wait-text could not get verify evidence from either kind of worktree. The plan worktree made at head start carries .fgos/installation as a link; the ignore pattern ends in a slash, which does not match a link, so the verb refused verify-tree-dirty naming only that link (ticket c-42755-1798267977604). A worktree from fgos worktree create has no .fgos, so the verb answered no project here (ticket c-46288-1798268055688), as it did for plan 261226-0940 (c-16243-1798256216688). A lead cannot remove the link or pass --dir. Since D-ADR0104 (one pre-land verify closes a plan) fgos coding verify is the only pre-land command, so such a lead has no way to verify.

# Done when

From a confined lead, fgos coding verify --base origin/main --worktree <path> runs its checks and writes evidence both for the plan worktree made at head start and for one made by fgos worktree create; a link that points elsewhere, or any other untracked file, is still refused as verify-tree-dirty. An owning test covers each case.

# Notes

p-nobk65t4lx (done) taught worktree remove and session finish to leave the link out, through the git component (installation_link in packages/git/rust/src/worktree.rs). status_clean in domains/coding/rust/src/test/changes.rs does not use it. Friction class: worktree-installation-link-counts-as-dirty.

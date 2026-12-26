---
id: p-nmtxgov2me
title: A checked-out fast-forward that bumps or removes a populated submodule moves the branch, then answers checkout-recovery-required
status: proposed
area: git
workType: bug
created: 2026-12-26
createdBy: planner:fgos-midr@fg-server2
---

# Why

When a worktree holds a populated submodule and the fast-forward only changes the submodule's commit, removes the submodule, or turns a tracked directory that holds its own repository into a submodule, Git leaves the submodule's files as they are. The door then reads git status, finds the checkout not clean and answers checkout-recovery-required, although the branch already moved. Nothing is lost, but an ordinary submodule update leaves the operation unfinished. fgOS runs in other projects, and those may use submodules.

# Done when

A checked-out fast-forward over each of the three shapes either finishes, or refuses by name before the branch moves, with a test that is red on the code before the fix. No content inside the submodule is lost.

# Notes

Seen on 2026-12-26 with probe tests against fast_forward_checked_out at commit b5c1b7df95, Git 2.53.0, while planning p-zp66dwzjhn. The submodule was clean at its recorded commit and held one file ignored by its own rules. The status read after read-tree is in packages/git/rust/src/refs.rs. Not checked: whether fgos git recover settles the operation, and how a land or a catch-up of the main checkout behaves for the same shapes.

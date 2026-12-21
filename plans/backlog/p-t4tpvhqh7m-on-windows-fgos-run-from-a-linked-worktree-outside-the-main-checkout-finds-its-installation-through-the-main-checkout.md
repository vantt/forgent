---
id: p-t4tpvhqh7m
title: On Windows, `fgos` run from a linked worktree outside the main checkout finds its installation through the main checkout
status: proposed
priority: P2
area: packaging-distribution
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-09
createdBy: lead:fgos-lti6@fg-server2
---

# Why

Linux and macOS are done on main (f8eade7843: the sh launcher follows a linked worktree to its main checkout; c84f654b71: the cmd launcher refuses one by name). The Windows launcher still cannot resolve the activation from a linked worktree; it waits on the cross-platform discussion.

# Done when

The Windows launcher resolves the activation of a linked worktree through its main checkout (git common dir), proven by a launcher test from a linked worktree outside the main checkout on Windows.

# Notes

Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-4vd4wcbl5d that is still open.

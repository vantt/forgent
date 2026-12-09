---
id: p-4vd4wcbl5d
title: "`fgos` run from a linked worktree outside the main checkout cannot find its installation (packaging-distribution, priority medium; seen 2026-11-19)"
status: proposed
priority: P2
area: packaging-distribution
created: 2026-11-19
---

# Why

The shim launcher walks up from `$PWD` for `.fgos/installation` (`packages/distribution/rust/src/launcher.sh` line 6, `launcher-cmd.txt` line 60), so in `forgent-worktrees/<wt>` it fails `no .fgos/installation found above <worktree>`, while the main checkout works.

# Done when

The launcher resolves the activation of a linked worktree through its main checkout (git common dir) when none is found above `$PWD`, on Linux, macOS and Windows; proven by a launcher test from a linked worktree outside the main checkout.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

2026-12-08: Linux and macOS are done on main (`f8eade7843`, the sh launcher follows a linked worktree to its main checkout; `c84f654b71`, the cmd launcher refuses one by name). Remains open: the Windows half waits on the cross-platform discussion; this branch changed nothing here.

2026-12-09, plan 261205-1709-stabilize-install-and-other-projects: Linux and macOS are done on main (`f8eade7843` sh launcher follows a linked worktree to its main checkout; `c84f654b71` cmd launcher refuses one by name). Open: the Windows half waits on the cross-platform discussion. Gate green: `c-23790-1796780005420` on main `2c9a355890`.

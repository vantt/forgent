---
id: p-guggj5ur4z
title: fgos commit in a linked worktree is refused host-missing
status: done
statusC: done
priority: P2
area: packaging-distribution
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

The worktree has no .fgos/installation/activation.json, so fgos commit answers 'host-missing: no fgos host binary found' unless FGOS_HOST_BIN points at a built host. Only an agent memory of the land recipe knows the workaround; no document does.

# Done when

A commit in a worktree finds the activated host through the main checkout, or worktree create provisions it.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).

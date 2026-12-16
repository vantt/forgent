---
id: p-yncm5wec4t
title: npm run build:skills fails in a fresh linked worktree of main with rule-owner-unknown
status: done
statusC: done
priority: P2
area: component-authority
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

Reproduced on a clean worktree of origin/main: the step fails with rule-owner-unknown for packaging-distribution, coding, council and marketing. It starts the land recipe's regenerate chain, so a lander cannot regenerate in a worktree. components.yaml lists packaging-distribution, so the model the step reads is probably an ignored or generated file missing in a new worktree. Not diagnosed.

# Done when

npm run build:skills succeeds in a fresh linked worktree, with a test or doctor row proving it.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).

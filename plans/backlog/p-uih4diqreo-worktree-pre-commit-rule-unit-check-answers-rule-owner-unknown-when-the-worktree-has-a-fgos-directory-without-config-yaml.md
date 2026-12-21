---
id: p-uih4diqreo
title: Worktree pre-commit rule-unit check answers rule-owner-unknown when the worktree has a .fgos directory without config.yaml
status: proposed
priority: P2
area: packaging-distribution
workType: task
discoveredFrom: p-kjljfqhh3h
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

In a linked worktree, `.githooks/pre-commit`'s rule-unit check answers `rule-owner-unknown` for every components/* and domains/* directory when the worktree has a `.fgos` directory but no `.fgos/config.yaml`: it then falls back to a missing default model directory. A stray ignored `.fgos/runtime` is enough to trigger it. The check passes with no `.fgos` at all, or with a copied config.yaml. The refusal does not name the missing config.

# Done when

A worktree commit passes without hand-copying config, or the refusal names the missing config.yaml.

# Notes

Same cause as p-kjljfqhh3h, whose text blames an old installed host (0.2.0); the true cause is the missing config.yaml in the worktree's .fgos, not the host version. Link this row to p-kjljfqhh3h.

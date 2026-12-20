---
id: p-kjljfqhh3h
title: "The installed fgos host (0.2.0) is too old to commit in a linked worktree: the pre-commit rule-unit check answers rule-owner-unknown"
status: done
statusC: done
priority: P2
area: packaging-distribution
workType: task
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The installed host at ~/.local/bin/fgos is version 0.2.0. In a linked worktree, .githooks/pre-commit's context-engine rule-unit check answers rule-owner-unknown for components/packaging-distribution and domains/coding, domains/council and domains/marketing, even with FGOS_HOST_BIN set to it. A commit only passes with the host of release sha256:7857efb4a135ef1119e4eca16a6ab0e74286913aae167a1f6a795d280e899afd. Doctor's active-release check does not flag this mismatch, so agents find out only when a commit is refused.

# Done when

A commit in a fresh linked worktree passes using the active release, or the hook names the release that must be activated.

# Notes

Related open row p-yncm5wec4t (same refusal in npm run build:skills). Found 2026-12-11.

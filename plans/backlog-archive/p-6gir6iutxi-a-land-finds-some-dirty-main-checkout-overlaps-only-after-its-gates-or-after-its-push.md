---
id: p-6gir6iutxi
title: A land finds some dirty main-checkout overlaps only after its gates, or after its push
status: done
statusC: done
priority: P2
area: git
workType: task
discoveredFrom: p-e5mc27lmev
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-p77u@fg-server2
---

# Why

Review of 2026-12-16. Git's prepare_land compares target tip to branch tip, so a path only the trunk changed counts as an overlap although the land does not write it, and is refused after all gates ran. A dirty file that the regeneration rewrites (for example AGENTS.md) is first checked at publish, after the push, and ends in recovery.

# Done when

prepare_land judges the merge-base diff like the early check, and a dirty main-checkout path that the regeneration or the door writes is refused before the push; each has a test in packages/git/rust/tests/land.rs or packages/supervision/rust/tests/land.rs.

# Notes

Both are older than plan 261213-0816-land-and-run-fail-early-visible. Places: packages/git/rust/src/land.rs land_gate and publish.

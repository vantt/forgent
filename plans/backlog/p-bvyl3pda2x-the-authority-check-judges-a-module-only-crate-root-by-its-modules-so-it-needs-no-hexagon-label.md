---
id: p-bvyl3pda2x
title: The authority check judges a module-only crate root by its modules, so it needs no hexagon label
status: proposed
priority: P3
area: component-authority
workType: task
dependsOn:
  - p-y6kt3hpykj
parent: p-imqzfvepfo
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-0042 gave the crate roots packages/supervision/rust/src/lib.rs (entry) and packages/land/rust/src/lib.rs (infra) exceptions lines (owner answer q-s74xar5r3e A), because the checker pins every Cargo dependency of a crate on its root file (check/cargo.rs) and judges the root by hexagon. The roots hold only mod, re-export and constant lines.

# Done when

The checker judges Cargo dependencies on the files that use them and skips a root that holds only module lines; both exceptions lines are removed and authority check --all stays at zero.

# Notes

Opened by plan 261218-0042-authority-violations-to-zero, whose exceptions lines name this row as the one that removes them. Related: p-y6kt3hpykj.

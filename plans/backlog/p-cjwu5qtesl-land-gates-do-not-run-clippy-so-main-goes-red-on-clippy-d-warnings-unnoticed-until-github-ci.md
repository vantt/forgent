---
id: p-cjwu5qtesl
title: Land gates do not run clippy, so main goes red on clippy -D warnings unnoticed until GitHub CI
status: proposed
priority: P2
area: supervision
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-13
createdBy: agent:claude-xuge@fg-server
---

# Why

On 2026-12-13 origin/main 46698287b9 failed cargo clippy --locked --workspace --all-targets -D warnings in six places (toolchain 1.99), which CI requires (.github/workflows/ci.yml:296). .fgos/config.yaml land.gates runs plan-contract-check, authority check, citation drift, cargo fmt --check, export-command-selectors, run-tests and cargo test, but no clippy, so each land can add a warning. Owner chose (2026-12-13, close of plan 261114-2051) to track this as a row, not to add the gate now.

# Done when

The owner has decided whether clippy -D warnings runs at land (scoped to the crates a land touches, like the cargo test gate) and, if yes, the gate is in land.gates and a land with a new warning is refused.

# Notes

Cost: a few minutes per land for touched crates. Trunk red of 2026-12-13 reported to plan 261125-2137 as event e4d0511230ced70a.

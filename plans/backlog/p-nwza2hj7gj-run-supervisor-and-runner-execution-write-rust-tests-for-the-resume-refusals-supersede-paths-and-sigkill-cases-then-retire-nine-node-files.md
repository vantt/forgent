---
id: p-nwza2hj7gj
title: "Run-supervisor and runner execution: write Rust tests for the resume refusals, supersede paths and SIGKILL cases, then retire nine Node files"
status: proposed
priority: P3
area: packaging-distribution
workType: task
parent: p-tjt3be7edz
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-oc4v@fg-server2
---

# Why

The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 4) found six run-supervisor and three runner Node files whose unowned behaviour has no Rust test: the --resume refusals resume-in-progress and attempt-still-running in packages/execution/engine/src/unit_run/start.rs appear in no Rust test at all (checked again with git grep on 2026-12-18), plus supersede paths, controller SIGKILL cases and terminal-fallback pane handling.

# Done when

Each listed behaviour has a Rust test next to its code, each Node file's unowned assertion names its new owner, then the nine files are retired.

# Notes

Depends on the measurement report. Part of p-tjt3be7edz.

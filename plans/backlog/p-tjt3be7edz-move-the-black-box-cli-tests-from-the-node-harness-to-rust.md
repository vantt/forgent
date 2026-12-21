---
id: p-tjt3be7edz
title: Move the black-box CLI tests from the Node harness to Rust
status: proposed
priority: P3
area: test
workType: task
dependsOn:
  - p-e3sxm4rlv5
discoveredFrom: p-e3sxm4rlv5
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-aiwa@fg-server
---

# Why

The shipped product has no Node code: a release is the Rust bin/fgos and bin/fgctl. Yet about 180 Node test files under test/ (largest groups rust-host, cli, setup, runner) only spawn the Rust binaries and check their output, so Node stays a test-time dependency and its harness (scripts/run-tests.mjs, per-file 600s watchdog, process-tmp-root) carries its own flake class. In the 2026-12-17 release check on main 0725168437, 16 node files failed, mostly 600s timeouts of these spawn tests under machine load near 150; none pointed at product code.

# Done when

Each black-box test that drives fgos or fgctl lives in the owning Rust crate's tests (for example with assert_cmd), its Node twin is retired in the same change with the new owning test named, and release.checks no longer needs the node suite for those behaviours. Tests of the repo's own Node scripts stay where they are.

# Notes

Feature idea under RUL104 (better, not bigger: a new feature is built only after the owner chooses it). The owner asked on 2026-12-17 to record it as a backlog row; it stays proposed until the owner orders it.

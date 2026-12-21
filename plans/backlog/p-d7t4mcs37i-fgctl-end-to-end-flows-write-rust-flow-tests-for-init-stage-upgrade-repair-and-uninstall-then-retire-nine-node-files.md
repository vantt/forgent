---
id: p-d7t4mcs37i
title: "fgctl end-to-end flows: write Rust flow tests for init, stage, upgrade, repair and uninstall, then retire nine Node files"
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

The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 3) found nine Node test files that drive fgctl, all PARTIAL. The Rust side has scattered unit tests, but the end-to-end flows have their only proof in Node: stage quarantine, upgrade and repair chaining, the degraded tail, and a full publish.

# Done when

Flow tests in apps/fgctl/tests or packages/distribution/rust/tests cover init, stage, upgrade, repair and uninstall through a real shim, each Node file's unowned assertion has a named Rust test, then the nine files are retired.

# Notes

Depends on the measurement report. Part of p-tjt3be7edz.

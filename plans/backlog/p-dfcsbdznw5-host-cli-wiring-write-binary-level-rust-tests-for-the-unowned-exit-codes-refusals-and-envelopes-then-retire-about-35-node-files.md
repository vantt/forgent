---
id: p-dfcsbdznw5
title: "Host CLI wiring: write binary-level Rust tests for the unowned exit codes, refusals and envelopes, then retire about 35 Node files"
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

The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 2) found that the Node files under test/cli, test/rust-host, test/setup, test/workflow, test/identity, test/observe, test/plugins and test/skills that drive the staged host are mostly PARTIAL: a Rust test owns the core rule, but the Node file also asserts exit codes, refusal codes or end-to-end flows that no Rust test asserts. Retiring them without new Rust tests loses those assertions.

# Done when

For each file in the measurement's per-file table of those groups, the unowned assertion has a binary-level test in apps/fgos/tests (cli_tests.rs where it fits), then the Node file is retired with the owning test named in the commit. It may split into cli + rust-host, and setup + the rest. No assertion listed as not owned is dropped.

# Notes

Depends on the measurement report. Low-confidence rows in the report need a fresh read before retiring. Part of p-tjt3be7edz.

---
id: p-5bfotvajc3
title: Measure the opt-in sccache cache with incremental kept for workspace crates
status: proposed
priority: P2
area: coding
workType: task
source:
  - discussion:ds-pv2ofknpmi
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-2353 phase 7 (cf3fbf4fda) adopted verify.compileCache=sccache with CARGO_INCREMENTAL=0. It cut a fresh-folder workspace build by 45% CPU-s but made the edit loop cost 77% more CPU-s, because incremental is off. Dependencies never compile incrementally, so caching only them while workspace crates keep incremental may keep most of the fresh-path saving without the edit-loop cost.

# Done when

Both arms (incremental off for all, incremental kept for workspace crates) are measured by the plan's measure protocol and run.rs adopts the cheaper one, recorded in measure-protocol.md.

# Notes

Source: plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md.

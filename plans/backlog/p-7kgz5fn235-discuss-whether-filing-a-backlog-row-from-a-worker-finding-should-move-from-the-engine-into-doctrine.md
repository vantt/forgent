---
id: p-7kgz5fn235
title: Discuss whether filing a backlog row from a worker finding should move from the engine into doctrine
status: proposed
area: runner
workType: task
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

The settle step files a row by itself from each fgos-discovered block, so a decision about what becomes work sits in code, against the rule that process stays out of code. It also files nothing when a run has no single source item.

# Done when

A settled decision that names who files the row, what happens to findings of a run with no source item, and what code and doctrine each keep.

# Notes

Facts on 2026-12-28: apps/fgos/src/wiring/discovered_work.rs files through the backlog add use case under the caller identity, once per run, capped and deduplicated by title and source (RUL45 (worker-discovered work reports: once per run, fail-safe, untrusted, capped and deduplicated)). A run with no single source item records nothing. Heads may already run backlog add, set and link; editing a row text is not open to shaper, planner or lead.

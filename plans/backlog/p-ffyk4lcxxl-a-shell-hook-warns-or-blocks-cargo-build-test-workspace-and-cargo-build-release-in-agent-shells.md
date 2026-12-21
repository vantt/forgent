---
id: p-ffyk4lcxxl
title: A shell hook warns or blocks cargo build|test --workspace and cargo build --release in agent shells
status: proposed
priority: P2
area: coding
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-2353 phase 9 put the compile-loop rule (check while editing, test once when done) into domains/coding/instructions/coding-verification-discipline.md, but it is advice only. Full workspace builds from many agents at once are the measured bottleneck (phase 8); one workspace build is about 300 CPU-s and about 18 GB written (phase 1). A hook changes shared agent-shell configuration, a trust-boundary change, so it needs an owner question first (block, warn only, or doctrine only; recommended: warn first, then block).

# Done when

An agent shell refuses or warns on those commands and names the allowed alternative (cargo check -p, fgos coding test run, fgos release check); agents on the closing-gate and release path are exempt; one test proves the refusal; the owner question has an answered q- id.

# Notes

Debt-ok criterion 3 of phase 9. Source: plans/261218-2353-rust-test-run-faster/reports/compile-loop.md.

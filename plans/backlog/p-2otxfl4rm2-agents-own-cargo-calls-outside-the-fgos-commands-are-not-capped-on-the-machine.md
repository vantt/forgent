---
id: p-2otxfl4rm2
title: Agents' own cargo calls outside the fgOS commands are not capped on the machine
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

Plan 261218-2353 phase 8 (0a9b55a09d) caps only cargo that fgOS starts (full-suite queue seats, CARGO_BUILD_JOBS = cores/3). It measured that an uncapped build next to a workspace build makes a 15 s build take 93-234 s. Agents' own cargo in their shells still runs with all cores and no seat. Options: a cargo wrapper on PATH that takes a build seat and sets CARGO_BUILD_JOBS; a sandbox or shell rule doing the same; or a global CARGO_BUILD_JOBS. Each changes shared shell or global config, so it needs its own owner question.

# Done when

The owner has chosen an option, and a raw cargo test typed in an agent shell either takes a seat of the full-suite queue with a bounded job count, or the row records why not, with measured numbers.

# Notes

Debt-ok criterion 3 of phase 8. Related: p-ffyk4lcxxl (hook on workspace and release builds in agent shells). Source: plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md.

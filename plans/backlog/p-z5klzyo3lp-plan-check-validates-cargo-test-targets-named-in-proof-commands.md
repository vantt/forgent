---
id: p-z5klzyo3lp
title: Plan check validates cargo test targets named in proof commands
status: proposed
priority: P3
area: coding-pack
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Three proof commands of plan 261218-1500 named cargo targets that do not exist (fgos has no lib target; driving_definitions and definitions are modules of the all test target). The implementer had to find equivalents by hand.

# Done when

fgos coding plan check warns when a proof command names a cargo package test target (--lib, --test <name>) that the package's Cargo.toml and tests directory do not declare.

# Notes

Source: plans/261218-1500-phase-time-from-work-item-phase-facts/reports/lead-261218-1756-closing-report.md; friction recorded by the implementer.

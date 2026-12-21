---
id: p-qe4u6pwu7r
title: Pure portfolio rules of supervision live in a domain-valued home, so portfolio_verdict.rs needs no exception
status: proposed
priority: P3
area: supervision
workType: task
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-0042 marked packages/supervision/rust/src/portfolio_verdict.rs hexagon domain by an exceptions line: the file is pure (builds plan facts, asks write-scope, graph and resource-referee) inside a component whose other files are use-case and infra.

# Done when

The pure portfolio files sit where the component value already says domain (a split of the supervision crate or module tree), the exceptions line is removed, and authority check --all stays at zero.

# Notes

Opened by plan 261218-0042-authority-violations-to-zero, whose exceptions lines name this row as the one that removes them.

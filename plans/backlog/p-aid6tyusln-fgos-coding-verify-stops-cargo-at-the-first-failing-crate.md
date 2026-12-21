---
id: p-aid6tyusln
title: fgos coding verify stops cargo at the first failing crate
status: proposed
priority: P2
area: coding-pack
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

In plan 261218-1217 the verify tests check stopped at fgos --bin after one flaky failure, so the other reached crates never ran; the lead had to rerun 28 crates by hand with --no-fail-fast.

# Done when

fgos coding test run (and verify's tests check) runs every reached crate even when one fails, and reports each crate's result.

# Notes

Source: plans/261218-1217-iron-law-refusal-from-facts/reports/lead-261218-1705-closing-report.md follow-up 4. The addon digest race half is covered by p-v3lldourz3 / plan 261218-1525.

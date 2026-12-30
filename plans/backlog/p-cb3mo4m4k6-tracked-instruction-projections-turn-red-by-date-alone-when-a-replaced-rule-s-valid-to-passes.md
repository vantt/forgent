---
id: p-cb3mo4m4k6
title: tracked instruction projections turn red by date alone when a replaced rule's valid_to passes
status: proposed
area: agent-context-engine
workType: bug
created: 2026-12-30
createdBy: agent:claude-i7q6@fg-server2
---

# Why

The two projection tests in test/setup/instruction-projections.test.mjs render as of today (UTC), so the committed AGENTS.md, shipped and effective rule sets become stale at 00:00 UTC (07:00 local) after any replaced rule's last day, with no commit. On 2026-12-30 this turned main red for every land and release. The shipped-set tests in Rust were made date independent by plan 261230-0736; the projections were only regenerated.

# Done when

Passing a replaced rule's valid_to cannot turn a land or a release red without a change in the tree, or the rerender happens on its own before it can; a missing or stale live rule still fails.

# Notes

Found by the review of plan 261230-0736-fast-p-5bxagyhnws.

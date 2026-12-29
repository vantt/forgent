---
id: p-wsrmfjeb6o
title: Start fgOS workers and heads with their CLI's ambient sources off (built on branch asc/ambient, shelved, not landed)
status: proposed
area: agent-start-context
created: 2026-12-29
createdBy: agent:claude-nq7s@fg-server2
---

# Why

A started agent still loads what its CLI finds by itself: the account's connectors and skills and the instruction files above the project. The work that switches these off was built on 2026-12-25 and then shelved (lead workflow review items X2, X3, X4, M6); without a row it is only a branch.

# Done when

The exclusion declared per CLI in instruction-readers.v1 is applied to workers and heads on main, claudeMdExcludes and the Codex setting are measured on the real CLIs, and the owner has said whether the secretary keeps the account connectors.

# Notes

Branch asc/ambient on origin, commit 71c5837b06 (10 files, about 370 lines: packages/agent-start-context/rust/src/ambient.rs, instruction-readers.v1, head_session/start.rs, unit_run_host/execution.rs, spec). 1012 commits behind main on 2026-12-29 and not re-tested. Codex side taken from its documentation, not measured. Turning connectors off for the secretary conflicts with the owner's 2026-12-26 plan to have the secretary read Drive and calendar, which is why it was shelved. Source: plans/reports/analysis-261225-0824-lead-workflow-design-review.md. Related: p-hbpacxb3mw.

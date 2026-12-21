---
id: p-7b6bx27ggp
title: Prove live that the keeper starts the standing order's next planner and that a passing hourly review delivers its findings to the supervisor queue
status: proposed
priority: P2
area: supervision
parent: p-fs3fn3enlo
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-uu66@fg-server2
---

# Why

Plan 261208-1813-no-waiting-on-people closed with criterion 8 met only by tests: no live planner start from the standing order was seen (the keeper sat idle at-cap, and an Idle verdict writes no event), and no review has yet delivered findings live, because the parser fix c4d83fe3ee was not on an activated release. Owner question q-5d5j4p3mjs was cancelled when the plan closed, so this row carries the debt. Source: plans/261208-1813-no-waiting-on-people/reports/closing.md, Named debt.

# Done when

On an activated release that carries c4d83fe3ee: one hourly review's findings appear on `fgos supervisor queue`, and one keeper tick with lead load under the cap starts the planner of the standing order's next step; both recorded with event ids in a report.

# Notes

Check at the first hourly review after the next rc activation. If the live planner start cannot be observed, the keeper's Idle reason needs a trace (it writes no event today).

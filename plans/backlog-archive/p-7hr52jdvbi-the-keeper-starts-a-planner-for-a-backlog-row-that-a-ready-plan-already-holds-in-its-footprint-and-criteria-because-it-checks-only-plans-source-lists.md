---
id: p-7hr52jdvbi
title: "The keeper starts a planner for a backlog row that a ready plan already holds in its footprint and criteria, because it checks only plans' source: lists"
status: done
statusC: done
priority: P2
area: supervision
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-5pe6@fg-server2
---

# Why

Keeper event supervision.keeper-start seq 18715 (2026-12-09T04:07:18Z) picked p-6rrwwlke77 (step plan, reason actionable). Ready plan 261207-1719-speed-stability-umbrella already holds that row: its footprint lists plans/backlog/p-6rrwwlke77-*.md, acceptance criterion 7 covers its widen half, and phase 15 closes it. The keeper's rule reads only each plan's source: list, and the umbrella's source names its discussion and p-2rrz76g6lv, so the row looked unplanned. A second planner for the same row would write a duplicate plan and waste a lane. Found by the hourly independent review unit-run-1796789365458-8fffe187.

# Done when

The keeper treats a row as planned when any non-done plan names it in source:, its footprint or its criteria (or the plan contract requires every held row in source: and the check refuses a plan that holds a row only by footprint), and a test proves the umbrella case picks nothing.

# Notes

No planner for p-6rrwwlke77 was live at 2026-12-09 11:20 +07, so nothing ran twice this time. Prior: p-7b6bx27ggp (keeper standing-order planner proof).

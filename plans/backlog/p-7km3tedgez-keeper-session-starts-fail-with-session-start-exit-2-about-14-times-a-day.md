---
id: p-7km3tedgez
title: Keeper session starts fail with session-start-exit-2 about 14 times a day
status: proposed
priority: P1
area: supervision
created: 2026-12-09
createdBy: supervisor:fgos-436h@fg-server2
---

# Why

The independent periodic review run unit-run-1796796618270-a08c25a8 (2026-12-09) counted 14 supervisor wakes in 24h ending start-failed with session-start-exit-2, and 12 supervision.keeper-raise events keeper-failed:session-start-exit-2, the latest 2026-12-09T04:08:44Z for plans/261208-1813-no-waiting-on-people. Two discussions (ds-aj3jnoasai, ds-gkn2smvs5h) hit round-cap after this same failure, so planners never started. The exit code carries no cause, so nobody can tell which refusal it was.

# Done when

A failed keeper session start records the start door's refusal code and reason instead of a bare exit-2, and the recurring cause found that way is fixed or has its own row.

# Notes

Evidence: fgos metrics query --kind fgos.supervisor.wake --since -24h; supervision.keeper-raise events in the project stream.

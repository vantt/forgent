---
id: p-7km3tedgez
title: Keeper session starts fail with session-start-exit-2 about 14 times a day
status: proposed
priority: P1
area: supervision
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-436h@fg-server2
---

# Why

The independent periodic review run unit-run-1796796618270-a08c25a8 (2026-12-09) counted 14 supervisor wakes in 24h ending start-failed with session-start-exit-2, and 12 supervision.keeper-raise events keeper-failed:session-start-exit-2, the latest 2026-12-09T04:08:44Z for plans/261208-1813-no-waiting-on-people. Two discussions (ds-aj3jnoasai, ds-gkn2smvs5h) hit round-cap after this same failure, so planners never started. The exit code carries no cause, so nobody can tell which refusal it was.

# Done when

A failed keeper session start records the start door's refusal code and reason instead of a bare exit-2, and the recurring cause found that way is fixed or has its own row.

# Notes

Evidence: fgos metrics query --kind fgos.supervisor.wake --since -24h; supervision.keeper-raise events in the project stream.

2026-12-17, fg-server2: much more frequent, and the code is now `start-refused` with no cause text. `fgos metrics query --kind fgos.supervisor.wake --since -24h --by fgos.supervisor.outcome,fgos.supervisor.error` gave 71 start-failed / start-refused against 12 started. From 18:06 to 19:30 (+07) seven starts in a row were refused (head-supervisor-forgent-2163 to 2169) while four events waited; 2170 started at 19:30. Starts 2145 to 2160 left the same trace: a run directory with no file in it. `start-refused` is returned from several places in apps/fgos/src/wiring/head_session/start.rs, some with a message, and that message is not in the wake record.

Two things hide the outage. The watcher tick logs `woke-supervisor (active)` on ticks whose wake outcome was backoff or start-failed, and the queue event says only "the supervisor could not be started". The cause is not established; free disk was about 20 GiB that day, equal to the configured floor of 20, which is worth checking first. Row p-we3cctiv5r was a duplicate of this one.

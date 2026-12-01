---
id: p-vxklimatrs
title: The hourly independent periodic review fails every run on gemini (infra-exec-failed), raising 1-3 session-no-result events per hour
status: proposed
priority: P1
area: supervision
created: 2026-12-01
createdBy: supervisor:fgos-7unr@fg-server2
---

# Why

Supervision queue on 2026-12-01 held ~150 session-no-result events; the hourly adhoc periodic review unit (capability review) settles execution-failure on gemini/agy in ~7 s, then its fallbacks fail too (e.g. unit-run-1796087944701-1ac1c659). No review runs and the queue floods.

# Done when

The periodic review completes on a working executor, or is disarmed while no executor can serve it; a failing run raises at most one event per cause.

# Notes

Related: executor failover to the next pool member p-ppvhyiiwsq, queue size p-zhytdzq7x6.

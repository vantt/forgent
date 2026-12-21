---
id: p-pe3zvyr3sk
title: The release gate's npm test times out under concurrent lead load even after the full-gate-under-load plan closed
status: proposed
priority: P2
area: packaging-distribution
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-ovfm@fg-server2
---

# Why

Release tickets c-1513492-1796701433716 and c-1307704-1796705507728 (2026-12-08) and c-2598817-1796802055030 (2026-12-09, 30 min, 3 leads live) all ended check-not-run because the recipe's npm test --test-concurrency=6 timed out. Plan 261208-1033-full-gate-green-under-load is done, but the gate still gives no verdict while leads run, so no release ships while work is in flight.

# Done when

A release run started while two leads and their workers are live finishes its npm test step within the recipe timeout and returns a verdict in three consecutive runs, or the recipe bounds the step to host load with a named cause; ticket ids are linked in this row.

# Notes

Evidence: plans/reports/supervisor-261208-1142-wake-drain.md, plans/reports/supervisor-261208-1224-wake-drain.md, help event ca9f55dcbb646bd7. Related: p-ibbgkehpsx (shared build cache for the release check checkout), p-vyzy7isj3z.

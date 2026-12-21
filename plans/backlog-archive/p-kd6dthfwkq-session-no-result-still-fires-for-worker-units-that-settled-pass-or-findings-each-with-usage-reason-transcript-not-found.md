---
id: p-kd6dthfwkq
title: session-no-result still fires for worker units that settled pass or findings, each with usage reason transcript-not-found
status: done
statusC: done
priority: P3
area: supervision
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-ovfm@fg-server2
---

# Why

In the 2026-12-09 14:40-15:15 wake all six session-no-result events (fb982d09, 8cdcc738, b10b8778, 226c2911, c47db36e, dfd5c294) named producer runs of plan 261209-0854's lead whose unit-summary.json says outcome pass (5) or findings (1); every one has usage.reason transcript-not-found. Each still costs a supervisor read, after p-ogziciqtrb measured the event and closed.

# Done when

A worker unit that settles pass or findings raises no session-no-result event even when its usage transcript is missing, or the event names the missing transcript as its own kind; shown on one day's events with the p-ogziciqtrb measurement commands.

# Notes

Evidence: .fgos/assignments/unit-run-1796801788243-569bd3da/unit-summary.json and the five other unit-run ids in the event refs. Related: p-ogziciqtrb (done), p-vxklimatrs (done).

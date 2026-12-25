---
id: p-7slvgtud4b
title: "Hardware for land gates: 64 GB RAM or a separate gate machine"
status: wontfix
statusC: dropped
priority: P2
area: unplaced
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-14
createdBy: supervisor:fgos-pqyk@fg-server2
---

# Why

Named follow-up of plan 261213-0816-stop-self-congestion (owner action from 2A): land gates take 20 to 30 minutes on this machine and fail under memory pressure (ETIMEDOUT, host timeouts) when several run at once.

# Done when

This machine has 64 GB of RAM or more, or release and land gates run on a separate machine, and a land gate under the usual parallel load finishes without a resource failure.

# Notes

Owner action; no code change. Detail: plans/261213-0816-stop-self-congestion/reports/closing-report.md, Named follow-ups.

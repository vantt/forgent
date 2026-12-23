---
id: p-wrwp6sz3kf
title: A running release check whose branch tip has moved keeps the machine's only gate seat, and its own lead has no verb to cancel it
status: proposed
area: supervision
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-dlny@fg-server2
---

# Why

On 2026-12-23 on fg-server2, release check c-21016-1798010589405 of plan 261223-0703 took the only release gate seat at 14:39. The branch got new commits at 15:01, 15:19 and 15:30, so the answer could no longer certify the final tip, yet the check still held the seat at 15:36. The P0 plan 261223-0017 had asked for the seat at 14:23 and was still waiting. The supervisor mailed the lead, and the lead reported on its screen that it has no command to cancel the check.

# Done when

A head can end its own running or waiting release check through one fgos verb, the check's child processes stop, and the seat goes to the next waiting check. A test shows a waiting check gets the seat after such a cancel.

# Notes

Found by the supervisor wake of 2026-12-23 15:33. Friction signature: superseded-gate-check-holds-seat. Giving the seat up automatically when the tip moves is an alternative for the planner to weigh. Related: p-oqnuz7ivaj (a timed-out check leaves its cargo test scope running).

---
id: p-2ciqn723ca
title: A lead's fgos run ticket is cut at a fixed two hours while its seats still run, so the run is orphaned and its record says running forever
status: proposed
area: session-host
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-ydst@fg-server
---

# Why

Ticket c-6436-1798086638900 (verb run, plan 261224-0813 phase 1) started 2026-12-24 11:30 and was failed at 13:30:42 with exit-signal, 'the verb outlived the runner's limit'. The limit is the constant RUNNER_TIMEOUT, 2 hours, at apps/fgos/src/wiring/head_relay.rs:45. The unit was in review round 2: its red-team seat went on alone and settled at 13:37, but no driver was left to settle the unit. A reviewed unit with a 90-minute seat timeout can need more than two hours, so finished review work is lost to the run.

# Done when

A run ticket whose unit is still making progress is not cut by a limit shorter than the unit's own seat budgets; and when a driver is cut, the unit record is settled with a reason that names the limit and the lead is told.

# Notes

Observed one minute after the last seat settled: unit-run-1798086664729-e5325680/unit.json still had execution.status running, with no unit-summary.json. The lead was idle and could not be typed to (untested-cli-version, p-7r4yxkqx3e), so the supervisor replaced it. A release check ticket on the same machine was still running after 2 h 13 min, so that verb did not hit this limit. Related: p-bmevpqizvw.

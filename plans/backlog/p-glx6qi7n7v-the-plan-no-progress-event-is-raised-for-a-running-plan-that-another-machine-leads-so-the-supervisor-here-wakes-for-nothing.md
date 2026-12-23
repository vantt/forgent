---
id: p-glx6qi7n7v
title: The plan-no-progress event is raised for a running plan that another machine leads, so the supervisor here wakes for nothing
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-peci@fg-server2
---

# Why

core/attention/definitions/plan-no-progress.query.json selects every plan whose latest status is running and that has no fgos.plan.activity or fgos.run.attempt record in the window. It has no host condition, and Observe records are local to a machine, so the run attempts of a plan led on another machine are never seen here. fgos supervisor plans already answers runningElsewhere: true for such a plan. Seen on fg-server2 on 2026-12-22T17:10:22Z, event 47bc6c7aa467fe24, for plan 261222-2218-native-addon-dev-host-small-fixtures, claimed by fg-server-sqs7es. An earlier wake recorded the same false verdict (plan is led on fg-server, not this machine).

# Done when

A running plan whose claim names another host raises no plan-no-progress event on this machine, and a stalled running plan claimed by this machine still raises it. A test covers both cases.

# Notes

Source: supervisor wake on fg-server2, 2026-12-23. The host of a plan is in its claim (fgos backlog show plan:<dir>); the existing reading is running_elsewhere in packages/supervision/rust/src/supervisor.rs. Which place applies the condition (the event record, the query or the watcher) is for the plan to choose.

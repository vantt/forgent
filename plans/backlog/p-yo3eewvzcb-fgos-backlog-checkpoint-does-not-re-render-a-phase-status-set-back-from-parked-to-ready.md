---
id: p-yo3eewvzcb
title: fgos backlog checkpoint does not re-render a phase status set back from parked to ready
status: proposed
priority: P2
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-qky6@fg-server2
---

# Why

On 2026-12-19 phase-05 of plan 261217-2011-macos-node-suite-portable was set ready through the door (store answers ready), yet two checkpoints (db93bc5dec and c41b2d46d9) left plan.md showing parked; the lead loops on plan check waiting for a render that never comes.

# Done when

A checkpoint after a phase status change through fgos backlog set renders that status into the plan phase table, proven by a test that sets parked then ready and checks the render.

# Notes

Related: p-zw7wpf3wxo (checkpoint judges widens by plan.md statuses). Found by the supervisor on help event 65abea2f6f126019.

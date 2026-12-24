---
id: p-kseqejvrjg
title: Settle whether fgosd is a real supervisor process or only a name for OS units, before the gateway cluster is planned
status: proposed
area: fgos-gateway
workType: task
source:
  - discussion:ds-dewrrfsb7k
created: 2026-12-22
createdBy: shaper:fgos-yt2s@fg-server
---

# Why

Discussion ds-64l3h22msc records an owner agreement of 2026-11-27: the OS service manager supervises gateway, bus and connector, and fgosd is only the name of the group. On 2026-12-22, in ds-wp7ibx6xtx, the owner described fgosd as a process whose main job is to stay alive and to control the other processes (event bus, gateway, watcher, scheduler). The two do not agree, and a planner reading only that agreement would build the other shape. New fact since that agreement: fgOS has no periodic pulse on Windows (packages/distribution/rust/src/timer.rs knows systemd and launchd only), which a supervisor process would cover the same way on every OS. Also since then: one scheduler per project starts the watcher as a job (ds-5o4n4rmclt), so the watcher would be the scheduler's child, not fgosd's.

# Done when

ds-64l3h22msc, when resumed, records the owner's answer on that agreement (kept or superseded), says who starts the scheduler and whether there is one per machine or per project, and its section 6 agrees with that answer.

# Notes

Source: owner in ds-wp7ibx6xtx-free-lead-slots-trusted-capacity round 5, 2026-12-22. Related: p-i33nf2avje (gateway cluster). Does not block the capacity measurement, which stays a scheduler job either way.

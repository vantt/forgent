---
id: p-kseqejvrjg
title: Settle whether fgosd is a real supervisor process or only a name for OS units, before the gateway cluster is planned
status: proposed
area: fgos-gateway
workType: task
created: 2026-12-22
createdBy: shaper:fgos-yt2s@fg-server
---

# Why

Discussion ds-64l3h22msc D17 (2026-11-27, owner agreed) says the OS service manager supervises gateway, bus and connector, and fgosd is only the name of the group. On 2026-12-22, in ds-wp7ibx6xtx, the owner described fgosd as a process whose main job is to stay alive and to control the other processes (event bus, gateway, watcher, scheduler). The two do not agree, and a planner reading only D17 would build the other shape. New fact since D17: fgOS has no periodic pulse on Windows (packages/distribution/rust/src/timer.rs knows systemd and launchd only), which a supervisor process would cover the same way on every OS. Also since D17: one scheduler per project starts the watcher as a job (ds-5o4n4rmclt D1, D7), so the watcher would be the scheduler's child, not fgosd's.

# Done when

ds-64l3h22msc, when resumed, records the owner's answer on D17 (kept or superseded), says who starts the scheduler and whether there is one per machine or per project, and its section 6 agrees with that answer.

# Notes

Source: owner in ds-wp7ibx6xtx-free-lead-slots-trusted-capacity round 5, 2026-12-22. Related: p-i33nf2avje (gateway cluster). Does not block the capacity measurement, which stays a scheduler job either way.

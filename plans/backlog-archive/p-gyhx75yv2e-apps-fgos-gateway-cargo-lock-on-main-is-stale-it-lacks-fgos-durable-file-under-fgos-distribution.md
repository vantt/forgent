---
id: p-gyhx75yv2e
title: "apps/fgos-gateway/Cargo.lock on main is stale: it lacks fgos-durable-file under fgos-distribution,…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

apps/fgos-gateway/Cargo.lock on main is stale: it lacks fgos-durable-file under fgos-distribution, so 'fgos gateway start' rebuilds and rewrites the tracked lockfile, leaving the main checkout dirty after every gateway start (seen on design-lap 2026-10-25 at main 9464fbde1). Refresh the lockfile and make the release/gate check catch a stale nested Cargo.lock.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-cw6daofbff
old status: todo
kind: task
deps: none
refs: none

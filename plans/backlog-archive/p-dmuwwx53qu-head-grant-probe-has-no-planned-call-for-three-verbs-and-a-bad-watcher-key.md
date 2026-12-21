---
id: p-dmuwwx53qu
title: "The head-grant probe reports five failed rows in every head: no planned call for session save, release check and supervisor widen, and watcher tune uses a key that is not tunable"
status: done
statusC: done
priority: P2
area: agent-confinement
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-09
createdBy: claude:vantt@fg-server
---

# Why

Live run on rc.15 (2026-12-08), identical in the supervisor and secretary heads: `test/live/head-grant-probe.live.mjs` ends with 5 failed rows, so its own pass condition (no failed row) cannot be met. Three say `no planned call for verb: session save | release check | supervisor widen`; `watcher tune --set enabled=1` fails with `watcher.enabled is not tunable`. These fail outside a cage too; the fifth failure, `session start`, is the identity timeout in the separate row.

# Done when

The probe has a safe planned call for each policy verb (or lists it as not called with a reason) and a tunable key for watcher tune, and exits with no failed row in a confined supervisor and secretary.

# Notes

The probe is owned by plan 261124-0004. Evidence: plans/261208-1813-confinement-live-after-rc/reports/probe-supervisor.json, plans/261208-1813-confinement-live-after-rc/reports/probe-secretary.json.

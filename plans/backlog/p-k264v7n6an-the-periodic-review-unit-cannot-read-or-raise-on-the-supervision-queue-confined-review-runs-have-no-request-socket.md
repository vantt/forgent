---
id: p-k264v7n6an
title: "The periodic review unit cannot read or raise on the supervision queue: confined review runs have no request socket"
status: proposed
priority: P1
area: supervision
created: 2026-12-01
createdBy: supervisor:fgos-gdep@fg-server2
---

# Why

Review unit-run-1796109737804-fcd74ebc (2026-12-01 07:25, gemini 4) ran and found four issues, but ended blocked: fgos supervisor plans/queue/raise answer request-socket-unavailable because a confined review Unit has no FGOS_HEAD_REQUEST_SOCKET (apps/fgos/src/routing.rs:772, apps/fgos/src/wiring/supervision.rs:4043), and fgos events status/export fail opening event-append.lock on a read-only mount. Every review now settles blocked and raises a session-no-result event, so its findings never reach anyone.

# Done when

A periodic review Unit reads supervisor plans/queue and delivers each finding with supervisor raise (or another door that lands on the queue), and read-only event-store verbs run under read-only confinement.

# Notes

Follows p-vxklimatrs (that row is the executor failure; this one is delivery after a successful run). Undelivered findings from that run, relayed by the supervisor: two playbook cases open since 2026-11-17 (wf-run-1794890645429-10371a2f, wf-run-1794897734802-4f2b8336); plan-ready-waiting watcher query names plans/261119-1730-supervision-powers-doors but the dir is 261119-1731; 94.9% of 2817 observe faults are event-store-end-trigger.

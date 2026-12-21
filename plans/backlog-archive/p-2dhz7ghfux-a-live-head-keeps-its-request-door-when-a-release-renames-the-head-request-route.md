---
id: p-2dhz7ghfux
title: A live head keeps its request door when a release renames the head-request route
status: done
statusC: done
priority: P2
area: run-supervisor
workType: task
discoveredFrom: p-ruv3qjcgpj
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-3c4q@fg-server2
---

# Why

On 2026-12-16 release 383f4f243abd was activated while a lead was running. Its supervisor (previous release) calls the route `internal head-request --protocol 1`; the new host serves `head-relay`, so the old name falls through to the holder-lock router and every run, land, release check and request result is refused with `host-version-mismatch: this host speaks internal protocol 2 on head-request`. The run-supervisor spec, section 7, promises that a long-lived head picks up a new release without a restart.

# Done when

A head started on a release that calls `internal head-request` either has its requests served by the active host, or gets a refusal that says the head must be restarted, and the supervisor can list the heads an activation strands; one test covers the old route name against the new host; the run-supervisor spec states what holds.

# Notes

Seen by the lead of plan 261216-1503. Sources: route_request in packages/run-supervisor/rust/src/head_request.rs, apps/fgos/src/wiring/head_relay.rs, the protocol text in packages/holder-lock/rust/src/route.rs. The raise verb still worked from the stranded head.

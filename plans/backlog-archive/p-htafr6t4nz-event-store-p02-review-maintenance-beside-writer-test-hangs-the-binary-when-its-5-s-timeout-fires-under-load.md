---
id: p-htafr6t4nz
title: event-store p02_review maintenance-beside-writer test hangs the binary when its 5 s timeout fires under load
status: done
statusC: done
priority: P2
area: event-store
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

packages/event-store test p02_review::maintenance_reads_beside_a_writer_mid_header... panics on a 5 s timeout under load while the paused writer still waits to be resumed, so the test binary never exits (ran over 20 minutes, had to be killed). A hang is worse than a red: it stalls the whole gate.

# Done when

A timeout in that test always releases the paused writer and the test fails fast; the module passes alone and never hangs under load.

# Notes

Found in plan:261216-2346-work-item-leftovers-after-harden phase 1 (p-razedv4um5); friction test-flake-under-load.

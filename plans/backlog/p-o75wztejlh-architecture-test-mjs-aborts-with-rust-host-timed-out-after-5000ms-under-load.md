---
id: p-o75wztejlh
title: architecture.test.mjs aborts with 'Rust host timed out after 5000ms' under load
status: proposed
priority: P2
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-14
createdBy: supervisor:fgos-pqyk@fg-server2
---

# Why

Trunk flake reported 2026-12-13 by plan 261213-0816-land-and-run-fail-early-visible: test/architecture.test.mjs aborts after 1 of 86 cases with 'Rust host timed out after 5000ms' under load, seen in land attempts 1 and 7 (.fgos/runtime/land/land-3687364-*.log, land-1094956-*-7.log), failing land gates on that machine.

# Done when

The architecture test does not abort on a host-call timeout under the usual land-gate load, and a land gate with parallel load passes it.

# Notes

Seen on fg-server.

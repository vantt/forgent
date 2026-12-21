---
id: p-3errlyr62p
title: context_engine test paths_belongs_to_check_only panics on BrokenPipe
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

Trunk flake reported 2026-12-14 by plan 261213-0816-land-and-run-fail-early-visible: apps/fgos/tests/context_engine.rs paths_belongs_to_check_only panics at line 92 when writeln! to the child's stdin hits BrokenPipe, because the usage-refusing door exits before reading stdin. It failed the p07 land gate after 38 minutes.

# Done when

The test tolerates the child exiting before it reads stdin (or does not write stdin to a door that refuses on usage) and passes repeatedly under load.

# Notes

Race between child exit and the test's stdin write.

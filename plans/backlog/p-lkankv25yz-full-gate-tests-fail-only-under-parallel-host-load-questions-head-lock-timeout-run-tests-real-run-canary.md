---
id: p-lkankv25yz
title: Full-gate tests fail only under parallel host load (questions_head lock timeout, run-tests real-run, canary)
status: proposed
priority: P2
area: event-store
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-03
createdBy: supervisor:fgos-kgyk@fg-server2
---

# Why

The tier-2 plan's release check went red 4 times on tests outside its footprint that pass alone: apps/fgos/tests/questions_head.rs:983 EventStoreLockTimeout (runs 3 and 4), test/scripts/run-test-canary.test.mjs:363 and run-tests.test.mjs real-run cases, a driver-loop scout test, fgctl git_wal_activation_gate.rs:349. Host load average was about 34 while other leads landed. A flaky full gate parks every plan's closing phase and blocks releases.

# Done when

Each named test either passes 10 consecutive full-gate runs at host load comparable to concurrent lands, or has a named cause and a fix (timeouts scaled to load or the shared resource isolated); evidence linked in this row.

# Notes

Evidence table: plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md (tickets c-3125902-1796286985696, c-3136100-1796289196459). Related: p-pn4q63tcf5 (event-store sweep NotFound in the same questions_head test).

---
id: p-v4twxqez47
title: "Trunk red: release Node checks fail (19 tests) on main at 2026-12-18"
status: dropped
statusC: dropped
priority: P1
area: release
workType: task
created: 2026-12-18
createdBy: supervisor:fgos-s7da@fg-server2
---

# Why

Release ticket c-2868151-1797566312130 ended checks-failed: fgos coding test run --only node exited 1 with 19 failing tests (controller-death recovery, fallback pane moves, dev-door Cargo output, fgctl-upgrade, help manifest byte-identity, E3 census, business-discussion detached HEAD). The machine was under load average about 30, so some may be timing-related. No release can ship until trunk is green or each red is owned.

# Done when

Each of the 19 failing tests is either fixed on main or proven flaky-under-load and owned by a named row, and fgos release run reaches released.

# Notes

Full log: .fgos/runtime/head-tickets/supervisor-forgent/c-2868151-1797566312130.log. Supervision event 1203a015ec47e952.

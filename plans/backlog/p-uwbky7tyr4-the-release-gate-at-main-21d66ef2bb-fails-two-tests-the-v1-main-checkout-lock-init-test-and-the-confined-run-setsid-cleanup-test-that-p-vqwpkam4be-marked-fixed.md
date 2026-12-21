---
id: p-uwbky7tyr4
title: "The release gate at main 21d66ef2bb fails two tests: the v1 main-checkout.lock init test and the confined-run setsid cleanup test that p-vqwpkam4be marked fixed"
status: proposed
priority: P1
area: packaging-distribution
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-o7kh@fg-server2
---

# Why

Release ticket c-1424578-1796798065875 (2026-12-09) ended checks-failed after about 25 minutes of npm test. Failing: 'a leftover v1 .fgos/main-checkout.lock file is never read: init passes over it' and 'ending a confined run leaves no process, whether it ignores SIGTERM or forked a setsid child'. The second was closed as done by plan 261208-1033-full-gate-green-under-load, so it has come back. No release runs until the gate is green, and the active release already drifts from the checkout.

# Done when

Both tests pass in a release check on a loaded host (or are proved flaky and fixed at the cause), and the next fgos release run answers released.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1424578-1796798065875.log. Supervision event 741c2c8150dd8d37. Related: p-vqwpkam4be.

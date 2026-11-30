---
id: p-aqrzttaszj
title: "test/runner/loop.test.mjs hits the 600 s file watchdog under load (testing, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: dropped
priority: P2
area: testing
created: 2026-11-29
---

# Why

The file took 604 s under load and hit the 600 s per-file watchdog.

# Done when

The file finishes well inside the watchdog under load, or is split by the module it proves.

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 3. It blocked no criterion of that plan.

Merged 2026-11-30 by the stabilization cleanup (ds-mqxkeqf44j cleanup list, owner approved): merge-into p-xzc4voe4zh

---
id: p-etfeqaaz3c
title: "Test transport_round fails a wall-clock bound under load (testing, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: done
priority: P2
area: execution-core
created: 2026-11-29
---

# Why

packages/execution/engine/tests/transport_round.rs:1748 bounds the handover by wall-clock time (579.9 ms observed) and fails at load average 20 and above.

# Done when

The handover proof no longer depends on elapsed wall-clock time, and passes at high load.

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 2. It blocked no criterion of that plan.

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 23d0475f22: the handover test asserts the supervisor still runs at handover, not elapsed time.

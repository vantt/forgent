---
id: p-zqhl44dv3e
title: fgos release check result names the failing tests
status: done
priority: P2
area: packaging-distribution
created: 2026-12-02
createdBy: lead:fgos-rr3j@fg-server2
---

# Why

Ticket c-21534-1796207689713 (2026-12-02) returned only green:false with npm test exit 1 and cargo test --workspace exit 101, no test names and no log. A confined lead cannot reproduce the unconfined gate (read-only fs, head socket env and pid namespace break 22 fgos tests in the sandbox), so plan 261201-1206 phase 12 parked with no way to tell whether the red is its own.

# Done when

A red release check result carries, per failing check, the failing test names (or a readable log path a lead may read), so a lead can decide fix-or-escalate without rerunning the gate.

# Notes

Seen while closing plan 261201-1206-component-authority-decision-kinds-and-rendered-prose; report reports/lead-261202-1810-phase-12-parked-on-red-gate.md.

Plan 261205-1653 (2026-12-07): landed in 3162c89b15; a red check's result carries its log path and failing test names.

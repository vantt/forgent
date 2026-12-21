---
id: p-gjurdvd6a7
title: Measure two release gates meeting on the new host and the warm npm test time after the gate-lane release is activated
status: proposed
priority: P2
area: unplaced
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-01
createdBy: supervisor:fgos-q7p5@fg-server2
---

# Why

Plan 261201-1157 (one release gate per machine) closed with criterion 7 (debt-ok) unmeasured: every gate it ran used the activated release from 2026-12-01 04:29 UTC, which predates the gate lane, the shared Cargo target and the reaper. Old-host gate npm test took 753 s and 780 s with a cold per-checkout Cargo build of about 2 m 20 s; root disk went 85 % -> 77 % -> 88 %. Evidence: plans/261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts/reports/lead-261201-1509-closing-report.md, Named debt.

# Done when

After a release containing 67539ec413 is activated, two gates started together on one machine are observed: the second waits on the gate lane or refuses gate-lane-busy, both build into the shared land Cargo target, no check checkout is left after both exit, and the warm npm test time is recorded next to the cold 1435 s of p-ibbgkehpsx.

# Notes

Debt of plan 261201-1157 criterion 7. Related rows: p-ibbgkehpsx, p-4bz6upn27k, p-444wtbb46w (all done).

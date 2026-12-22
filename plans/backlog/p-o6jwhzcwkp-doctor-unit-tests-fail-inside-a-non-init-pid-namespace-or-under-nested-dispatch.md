---
id: p-o6jwhzcwkp
title: Doctor unit tests fail inside a non-init PID namespace or under nested dispatch
status: proposed
priority: P2
area: unplaced
workType: task
created: 2026-12-20
createdBy: supervisor:fgos-grb4@fg-server2
---

# Why

cargo test -p fgos --bin fgos has 8 deterministic red tests on trunk: wiring::doctor::confinement::tests (7) use dead_pid without pidNs so judge_here answers Unknown, and the wiring::doctor::workflow sentinel test refuses when FGOS_DISPATCH_DEPTH is set. Every plan closing gate inherits this red. Evidence: help event 741bc49593fc0ad1 from plan 261220-1821-fast-p-by4qglvlfb, report .fgos/assignments/unit-run-1797782587357-0968ba0b/producer/1/runs/01/worker-output/outbox/report-1.md.

# Done when

cargo test -p fgos --bin fgos is green inside a confined run (non-init PID namespace) and with FGOS_DISPATCH_DEPTH set, with no test-only skip switch.

# Notes

Related to p-lu3paxjjci (gc of dead runs and PID namespaces).

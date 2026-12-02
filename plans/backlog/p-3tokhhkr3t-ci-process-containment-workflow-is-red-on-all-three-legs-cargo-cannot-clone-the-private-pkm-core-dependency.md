---
id: p-3tokhhkr3t
title: "CI process-containment workflow is red on all three legs: cargo cannot clone the private pkm-core dependency"
status: proposed
priority: P2
area: process
created: 2026-12-02
createdBy: supervisor:fgos-2k7l@fg-server2
---

# Why

fgos-agent-context-engine depends on the private pkm-core crate, which CI cannot fetch, so the process-containment workflow fails before any step runs and the Windows clippy gate (p-pjc36yau3r) can never be reached.

# Done when

The process-containment workflow fetches or vendors pkm-core (or gates that crate out of the CI build) and runs green on all three legs.

# Notes

Criterion 3 debt of plan 261202-0538 (plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261203-0214-tier-0-close.md); blocks p-pjc36yau3r.

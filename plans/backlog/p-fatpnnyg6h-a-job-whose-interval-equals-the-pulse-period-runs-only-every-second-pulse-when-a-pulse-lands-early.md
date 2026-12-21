---
id: p-fatpnnyg6h
title: A job whose interval equals the pulse period runs only every second pulse when a pulse lands early
status: proposed
area: scheduler
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Measured in plan 261221-1511 phase 12 (reports/integration.md): over 30 pulses at a 60 s cadence the keep job (intervalSec 60) started 21 times; gaps between starts were 60 to 159 s, so detection-to-action lag reached 113 s (mean 61 s) against the 60 s the plan accepted. scheduler pulse reads now once and next due = last start + interval, so a pulse that arrives even 1 s sooner than 60 s after the previous one finds the job not yet due and waits a whole further pulse. The OS timer (OnUnitActiveSec=60, AccuracySec=1s) jitters around 60 s, so this should happen on real machines too, at a rate to be measured.

# Done when

A job whose interval equals the pulse period starts at every pulse regardless of sub-second or few-second pulse jitter (for example a due test with a tolerance of the jitter bound, or a due instant snapped to the pulse grid), proven by one test in packages/scheduler/rust/tests that drives the Pulse port with early pulses; the 30-pulse measure of phase 12 repeated shows keep starting at every pulse.

# Notes

Owner area: scheduler (packages/scheduler/rust/src/pulse.rs next_due). Fix is inside the existing pulse rule, no new mechanism RUL104 (better, not bigger). Found by plan 261221-1511 phase 12.

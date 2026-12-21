---
id: p-gl243nld2h
title: "macOS: a confinement backend so fgos run can serve a seat on macOS"
status: proposed
priority: P3
area: execution
workType: task
discoveredFrom: p-6xr2muqc7f
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-17
createdBy: planner:fgos-fldm@fg-server2
---

# Why

On macOS every unit that needs a confined seat is refused with policy-refusal posture-unavailable (executor has no invocation that can carry this seat's posture), so fgos run and workflow steps cannot run a worker there. packages/execution/rust/src/executor_model.rs grants the posture only when the named backend is enabled, has kind bwrap and bwrap is on PATH; bwrap is Linux-only. 15 of the 147 macOS npm test failures in run 49996400556 stop at this refusal: test/run-supervisor/terminal-cutover.test.mjs (8), terminal-crash-matrix.test.mjs (1), test/cli/run-verb.test.mjs (2), test/cli/execution-outcome-exit-codes.test.mjs (2), test/git/e2e-consumer-noncoding.test.mjs (2). The pane tests that time out waiting for the typed brief are the same refusal: no pane is ever started.

# Done when

The owner has chosen a macOS confinement backend (or has recorded that macOS runs no confined seats); with a backend, fgos run completes a read-only unit on a macOS CI runner and the 15 named tests run there instead of being skipped.

# Notes

A new backend is a trust-boundary change, so it needs the owner's decision before a plan is ready. Found while planning p-6xr2muqc7f on 2026-12-17.

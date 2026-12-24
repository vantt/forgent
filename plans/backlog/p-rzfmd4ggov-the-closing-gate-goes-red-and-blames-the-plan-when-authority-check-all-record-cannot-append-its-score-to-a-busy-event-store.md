---
id: p-rzfmd4ggov
title: The closing gate goes red and blames the plan when authority check --all --record cannot append its score to a busy event store
status: proposed
area: component-authority
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-e3kd@fg-server
---

# Why

On 2026-12-24 the closing gate of plan 261222-1321 at 86b11b36f2 (ticket c-1350373-1798054840503) failed `fgos coding authority check --all --record` with "the score could not be written: the event store kept moving". No verdict on the branch's layering violations was printed, yet the gate labelled the check `introduced` and answered noNewRed false. A plan is held by other sessions' writes, not by its own change, and needs another full gate run.

# Done when

Concurrent appends to the project stream during authority check --all --record no longer turn the check red when the scan itself passes, and the scan verdict is always printed even when the score cannot be recorded. A test appends to the same stream during the record and shows both.

# Notes

Read in the code, not reproduced: domains/coding/rust/src/authority/score.rs, record() calls append_after_read with APPEND_ATTEMPTS = 8 and turns AppendFault::Stale into an error. How the gate labels such a check was not read. Evidence: plans/261222-1321-free-agent-slots-per-machine/reports/phase-09-integration.md. The lead of that plan recorded a friction report on the misleading label.

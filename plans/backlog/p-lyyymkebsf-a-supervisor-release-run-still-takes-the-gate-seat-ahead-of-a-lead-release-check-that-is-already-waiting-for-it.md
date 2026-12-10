---
id: p-lyyymkebsf
title: A supervisor release run still takes the gate seat ahead of a lead release check that is already waiting for it
status: done
priority: P2
area: supervision
created: 2026-12-09
createdBy: planner:fgos-el2t@fg-server2
---

# Why

Row p-oltzcvhioi asked for two things: a caller refused or waiting on the gate seat is told who holds it, and a release run does not take the seat ahead of a queued lead check. Plan 261208-1033-full-gate-green-under-load built the first (0b27413b57, 919ae53e2f) and its closing report (reports/lead-261209-0620-closing-report.md) marked the row done. The second half is not built: plan 261208-1153-land-gate-blockers-group1 reports/closing.md names it as debt (a waiting marker and a per-caller rule in the shared seat code). On 2026-12-07 release run c-3840904 held the seat while lead check c-23568 waited 1800 s and failed gate-lane-busy (events 0753f9a9125d6d80, ed95a311ddce83b7).

# Done when

A release run that finds a lead release check waiting for the gate seat does not take the seat ahead of it; a waiting marker left by a dead waiter older than release.gate.waitSec is ignored; rollback and release check keep today behaviour; one owning test in packages/run-supervisor/rust/tests/head_request.rs proves it.

# Notes

Remainder of p-oltzcvhioi. Planned as phase 3 of plans/261209-0854-heads-records-and-doctor: extend take_gate and the holder file in packages/run-supervisor/rust/src/head_request.rs with one waiting marker and one per-caller rule, no queue (better, not bigger).

Closed by `f55cc61e6d`. Owning test: `a_release_run_waits_while_a_fresh_lead_check_waiting_marker_exists_takes_the_seat_once_it_is_gone_ignores_a_marker_older_than_the_gate_wait_and_a_check_or_rollback_ignores_the_rule` in `packages/run-supervisor/rust/tests/head_request.rs`.

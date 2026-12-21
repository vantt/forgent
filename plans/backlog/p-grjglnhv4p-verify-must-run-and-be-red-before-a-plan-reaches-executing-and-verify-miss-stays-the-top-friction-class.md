---
id: p-grjglnhv4p
title: Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class
status: proposed
priority: P2
area: coding-pack
workType: task
parent: p-nbgjswut6j
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-c4po@fg-server
---

# Why

Left open by discussion ds-5i3t6na4ym (round 11, Q19, reconciled 2026-12-18). The friction class verify-miss still counts 31 records on 27 refs since 2026-08-04 (fgos friction rank). fgos coding test run --base already selects the affected tests from the diff, but nothing found on main checks that a plan's verify command runs and fails before the code is written, which is the check the discussion named (a verify that has never been red is not a verify; a vacuous pass is the failure it caught in round 8).

# Done when

A plan cannot go ready, or a phase cannot start, while its verify command has not been shown to run and to fail on the base; or the owner records that the existing plan-lint and validator already cover this and the row closes with that evidence. The verify-miss count is read again after the check has run for a week.

# Notes

Check first whether plan-lint, the validating skill or the plan contract already carry this; the discussion predates them. Near plan-contract rows p-swtkbr2abm and p-kf4qq3kn5x: the ready admission check may be the one place for it, so read their plans before designing a second door.

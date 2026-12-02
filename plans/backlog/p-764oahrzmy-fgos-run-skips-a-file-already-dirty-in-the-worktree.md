---
id: p-764oahrzmy
title: "fgos run does not commit a file that was already dirty in the worktree (runner, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: done
priority: P2
area: runner
created: 2026-11-29
---

# Why

The runner commits only changes the worker makes in its own round. An edit left uncommitted by an earlier unit in the same worktree is never committed, and the run is judged inconclusive. The p04 worktree's leftover version.rs edit is one case.

# Done when

A run either commits or refuses by name a file that was dirty before it started; it is never silently judged inconclusive.

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 9. It blocked no criterion of that plan.
2026-12-02: fixed by plan 261202-1740, commits 969d9f2a87, cde930b013; a passing run commits a file dirty before it, pinned to its settle hash, or refuses by a named pre-existing-dirt-* code. Set done when the plan closes.

Done 2026-12-03 by plan 261202-1740-ops-blockers-the-five-faults-that-stall-the-machine, landed in 176ffe729a and 4f38b455f1.

---
id: p-764oahrzmy
title: "fgos run does not commit a file that was already dirty in the worktree (runner, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: proposed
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

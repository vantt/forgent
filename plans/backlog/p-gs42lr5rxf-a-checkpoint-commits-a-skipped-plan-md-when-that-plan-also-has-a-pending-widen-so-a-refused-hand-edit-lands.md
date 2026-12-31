---
id: p-gs42lr5rxf
title: A checkpoint commits a skipped plan.md when that plan also has a pending widen, so a refused hand edit lands
status: proposed
area: work-item
workType: task
created: 2026-12-31
createdBy: planner:fgos-e3zt@fg-server
---

# Why

In apps/fgos/src/wiring/backlog_checkpoint.rs, render writes pending widens into plan.md before the judge loop, and the commit list then adds every path of door.paths() without asking is_skipped. When the load skips that plan.md because it refuses a hand edit in it, the file is committed anyway, with the refused edit. Found by reading the code in the reality check of plan 261230-2139-checkpoint-plan-and-rows-together; not run.

# Done when

A test in apps/fgos/tests/backlog_checkpoint.rs with a pending widen and a refused hand edit in the same plan.md shows that the refused edit is not landed and that the pending widen is not lost: it is still pending or it is landed by a later checkpoint.

# Notes

Leaving the path out of the commit list alone is not enough: the settle may then clear a widen that never landed. The redesign in p-e5hfbk7yuj may remove this path; check it first.

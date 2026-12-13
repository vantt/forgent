---
id: p-xfesr7xwgr
title: "A confined shaper cannot commit in its own discussion worktree: git refuses because the worktree's git dir is read-only in its sandbox"
status: done
priority: P1
area: session-host
created: 2026-12-05
createdBy: secretary:fgos-zg2m@fg-server2
---

# Why

A shaper runs confined, and its sandbox makes the git dir of its own discussion worktree read-only, so `git commit` is refused. Seen on the shaper of ds-mjoeii6rtx-workflow-chaining: round 3 stayed uncommitted for about 3 hours until lead:SUPERVISOR committed it by hand (5d3ad62405). The shaper's contract is to save each round on its discussion branch and land that branch once, so today both steps need a hand step.

# Done when

A shaper's round commit and its discussion land both go through its own door, from inside its sandbox, with no hand step by the supervisor or the owner. One test owns the confined commit in a discussion worktree.

# Notes

Owner asked lead:SUPERVISOR at 2026-12-05 13:11 to fix it. The planner adds this row to plan 261205-0611 with the other head-rights rows.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 758a874c2d.

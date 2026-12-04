---
id: p-np7smclwwk
title: Unit and phase worktrees build a private 5-50 GB cargo target instead of the one per-machine target the land door uses (packaging-distribution, priority high; lead:SUPERVISOR 2026-12-04)
status: proposed
priority: P1
area: packaging-distribution
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

The owner approved one fixed cargo target per machine (ds-e6j4mqobei option C, 2026-11-24; ds-sk6z2kthec round 4: the land door and the release gate share one cargo target per machine). The land door and the release gate already use LAND_CARGO_TARGET, but the worktrees of units and phases (lead, worker) still each build a private target of 5-50 GB, so the disk dropped to 17-53 GB several times between 2026-12-02 and 2026-12-04. This is inside the approved direction; no new owner decision is needed.

# Done when

A unit or phase worktree created through the worktree door builds into the same fixed per-machine target through the same door the land door uses, with no second path; a test proves two worktrees share it; the disk no longer fills from per-worktree targets. The closed-lane target reaping verb is p-ces4w7vbsi.

# Notes

Related: p-ces4w7vbsi (reap targets of closed lanes, proposed) and p-l54vuzupa5 (7 GB mutation checkout under each worktree target). Tier-9 plan 261204-0915 lists p-ces4w7vbsi under 'left out: owner pick', so placing both rows there needs the supervisor and a planner to amend that plan.

Owner agreement 2026-12-04 11:32 (relayed by lead:SUPERVISOR): covers this row together with p-ces4w7vbsi, the disk-fix half; placement goes to the planner of ds-mqxkeqf44j.

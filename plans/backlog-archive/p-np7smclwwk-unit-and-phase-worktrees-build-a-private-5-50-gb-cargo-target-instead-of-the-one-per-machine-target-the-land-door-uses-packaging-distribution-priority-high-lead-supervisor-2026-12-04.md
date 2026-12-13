---
id: p-np7smclwwk
title: Unit and phase worktrees build a private 5-50 GB cargo target instead of the one per-machine target the land door uses (packaging-distribution, priority high; lead:SUPERVISOR 2026-12-04)
status: done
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

Done by plan 261204-1134-tiers-0-8-late-rows phase 3, landed at 905692d06d (2026-12-05). `point_cargo_at_land_target` moved into `provision::provision`, so every worktree the door creates (work, dispatch, verify) writes `[build] target-dir` = `LAND_CARGO_TARGET` through one call site, does its three Git needs through the git port (new `mark_skip_worktree` shares the one spawn site), and relocation of an orphaned checkout goes through the same `around_removal` door as remove. Proof `a_unit_worktree_made_by_the_work_door_also_builds_into_the_land_target_and_stays_clean`.

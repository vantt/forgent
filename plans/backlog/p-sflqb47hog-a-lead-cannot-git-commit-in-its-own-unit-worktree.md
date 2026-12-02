---
id: p-sflqb47hog
title: A lead cannot git commit in its own unit worktree
status: done
priority: P1
area: runner
created: 2026-12-02
createdBy: secretary:fgos-nlbq@fg-server2
---

# Why

A lead that works in its own unit worktree has no door to commit what a unit left there, so uncommitted unit work has to be re-applied by patch into a fresh worktree. Tier 0 lost about two hours doing this (plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261202-1340-tier-0-phase-9-handoff.md, section Pre-existing dirt). It is the same failure as p-764oahrzmy, seen from the lead's side.

# Done when

A lead can commit work left in its own unit worktree through a named door, or the run refuses by name; no unit work is re-applied by patch just to get it committed.

# Notes

Owner order narrow B, 2026-12-02 17:45 (relayed by lead:SUPERVISOR). Belongs to the ops-blockers plan 261202-1740, fault 5, with p-764oahrzmy. If the fix needs a Git write grant for the lead, that is a trust-boundary change and goes to the owner once.
2026-12-02: fixed by plan 261202-1740, commits 969d9f2a87, cde930b013; the run commits inherited dirt or refuses by name, so unit work no longer needs a patch re-apply. Set done when the plan closes.

Done 2026-12-03 by plan 261202-1740-ops-blockers-the-five-faults-that-stall-the-machine, landed in 176ffe729a and 4f38b455f1.

---
id: p-gvus42yym6
title: A phase landed outside the phase land door leaves the work-item record saying the phase is not done
status: proposed
priority: P1
area: supervision
workType: task
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-x2in@fg-server2
---

# Why

On 2026-12-14 another machine landed phases of two plans through side branches (for example commit 3d6c9b4f4f, 'Phase 8 of plan land-and-run-fail-early-visible', and a merge of fix/fl-rest). The phase facts stayed ready or draft and the plan.md phase tables stayed old, so on 2026-12-16 this machine read the record as unfinished, started leads, and spent about two hours of review, fix and gate runs on plans whose code was already on main. The 44 hours between the last commit of the first machine and the first commit of the second were not work, they were nobody running the plan.

# Done when

A land that carries 'Phase N of plan X' (or lands a plan branch) either writes the phase fact done through the work-item door in the same step, or the land door refuses it with a code that names the phase fact to write; and the supervisor reads a phase as done only from the fact, so a lead started later sees the true remainder.

# Notes

Found 2026-12-16 by the supervisor while comparing the closing-report tests of plans 261213-0816-land-and-run-fail-early-visible and 261213-0816-fast-lane-and-unblocking with main before the day: all eight named tests already existed on main at e1da73d680. Evidence is test names and feature names, not a line-by-line diff.

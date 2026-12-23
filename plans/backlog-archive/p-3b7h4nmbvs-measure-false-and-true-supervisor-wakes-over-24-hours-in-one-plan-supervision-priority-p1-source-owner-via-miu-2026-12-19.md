---
id: p-3b7h4nmbvs
title: "Measure false and true supervisor wakes over 24 hours in one plan (supervision, priority P1; source: owner via Miu, 2026-12-19)"
status: done
statusC: done
priority: P1
area: supervision
workType: task
goal: p-zo3fzdvn5e
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-oug5@fg-server
---

# Why

The owner asked on 2026-12-19 to group these open rows into one plan and start a planner for it. Two rows count wakes over 24 hours on the installed release (after fix e5833f6a2e, and at the new limits of lead-turn-ended and session-idle). One measure and one report serve both.

# Done when

One measurement door writes both counts through `fgos metrics record`; the plan cites both rows under source; a result that shows too many false wakes opens a named follow-up row instead of being fixed here.

# Notes

Children are linked with --parent to this row. The planner reads each child row for its Done when. Keep the plan draft; never set it ready (the fg-server supervisor would admit it). Children: p-kaukxf2xwf, p-ib5ar6pqxj

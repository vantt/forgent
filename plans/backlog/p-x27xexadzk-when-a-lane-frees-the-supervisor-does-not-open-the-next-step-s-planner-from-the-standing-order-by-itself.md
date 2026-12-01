---
id: p-x27xexadzk
title: When a lane frees, the supervisor does not open the next step's planner from the standing order by itself
status: proposed
priority: P1
area: supervision
created: 2026-12-01
createdBy: secretary:fgos-y2re@fg-server2
---

# Why

After plan 261130-0940 closed at 2026-11-30 22:34 both lanes were free and plans/standing-orders.md (2026-11-30 evening) named Step 1b next, but no planner opened until lead:SUPERVISOR raised event 33728629a13ec264 on 12-01 08:30 asking for it. The order says a planner writes the plan for each item when its lane comes, yet nothing reads that order when a plan closes. Related: p-7ug5z2ekpr, p-waxzxz5mio.

# Done when

On a plan-done or lane-free event, the supervisor reads the newest standing order and starts the planner for the next unplanned step (at most two lanes), with no human push.

# Notes

Source: owner order 2026-12-01 09:35 relayed by lead:SUPERVISOR. Attached to Step 1b in plans/standing-orders.md. Priority P1.

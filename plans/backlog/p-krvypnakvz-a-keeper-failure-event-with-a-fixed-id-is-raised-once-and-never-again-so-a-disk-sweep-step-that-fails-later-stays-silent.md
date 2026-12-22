---
id: p-krvypnakvz
title: A keeper failure event with a fixed id is raised once and never again, so a disk sweep step that fails later stays silent
status: proposed
area: supervision
workType: task
discoveredFrom: p-orrtgr5733
created: 2026-12-22
createdBy: planner:fgos-upvp@fg-server2
---

# Why

The supervision queue refuses an event id it has ever recorded: Queue::raise (packages/supervision/rust/src/queue.rs) answers Duplicate when the folded history holds the id, whether or not the event was handled. raise_tending_failure_with_detail (apps/fgos/src/wiring/supervision.rs) builds the id from the rule, the step and the code only, for example tend:disk-sweep:targets-trim-failed. Read in the code on 2026-12-22 while planning p-orrtgr5733: after such an event is raised and handled once, the same step failing again weeks later raises nothing. The id also names no machine, so where two machines share the event history, one machine's failure hides the other's. Not yet reproduced on a live store.

# Done when

A tending failure that comes back after its event was handled raises a new event, a failure that keeps repeating still raises at most one open event, and the same failure on two machines raises one event for each; a test shows all three.

# Notes

The plan for p-orrtgr5733 gives its own new event an id with the machine and the day, and leaves the existing ids alone. The other callers are release-rotation, login-refresh, question-defaults and the head ticket step in supervision.rs.

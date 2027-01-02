---
id: p-4ho6e5agwo
title: "Live proof: printing stays cheap after activation and both machines copied all row text into the record"
status: proposed
area: backlog
workType: task
notBefore: 2027-01-04T08:00:00Z
waitingOn: owner:supervisor
created: 2027-01-02
createdBy: lead:fgos-aoop@fg-server
---

# Why

Plan 261231-1228-backlog-view-off-main is on main (912c19a175). Two of its core criteria can only be proven on the activated release: criterion 14 (cost of printing) and criterion 19 (the copy of the row text). Its rollback was also never rehearsed with a real older release, and the copy makes the record the original, so going back is harder after it.

# Done when

1. Before the copy: with the release that runs before this one, in a scratch clone, the rows, texts and footprint it shows after the steps in the plan's Risks and rollback are right, or the difference is written down and the owner has seen it.
2. Criterion 19: `fgos backlog import --text` ran once on each machine, only after BOTH run the new release, with 0 rows unmatched on each.
3. Criterion 14, over the 7 days after activation: at most 6 prints a day per machine, a p50 merge-slot hold of at most 15 seconds per print, at most 120 seconds of holding a day per machine.

# Notes

Owner: supervisor. First look 24 hours after activation; if the release is not active on both machines by then, move the date. Nothing prints before the copy is complete. Scratch numbers: copy of 2,118 rows 1.5 s with 0 unmatched, holds of 1.16 s and 1.00 s. See plans/261231-1228-backlog-view-off-main/reports/integration.md.

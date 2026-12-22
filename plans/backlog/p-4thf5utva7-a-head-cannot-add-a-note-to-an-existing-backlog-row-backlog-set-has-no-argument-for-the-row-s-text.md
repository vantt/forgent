---
id: p-4thf5utva7
title: "A head cannot add a note to an existing backlog row: backlog set has no argument for the row's text"
status: proposed
area: work-item
workType: task
created: 2026-12-22
createdBy: planner:fgos-mj7d@fg-server
---

# Why

backlog set changes facts only (status, goal, tier, risk and so on); no backlog verb appends text to an existing row, so a decision made after the row was opened can only be added by editing the row file, which a planner may not write. On 2026-12-22 the owner told a planner session that the keeper starts discovery (row p-qs6jwxxcqi). The planner could not record that on the row and mailed the secretary instead. The row was created on fg-server and its file did not exist on the planner's machine, fg-server2.

# Done when

Any head whose persona may run backlog set can append a note to an existing row through the backlog door, from any machine, whether or not the row's file is on main yet; the note carries its writer and date, earlier text is kept, show or the rendered row file shows it, and one test at the door proves it.

# Notes

Owner agreed to open this row on 2026-12-22. Contract: packages/work-item/contracts/backlog-door.v1.json (verb set). Append only, not a rewrite of why or doneWhen: that is the proposer's reading, to settle when the row is planned.

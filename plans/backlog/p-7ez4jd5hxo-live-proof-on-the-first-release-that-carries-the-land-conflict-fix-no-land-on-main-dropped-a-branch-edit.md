---
id: p-7ez4jd5hxo
title: "Live proof: on the first release that carries the land conflict fix, no land on main dropped a branch edit"
status: proposed
priority: P1
area: supervision
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-16
createdBy: supervisor:fgos-e225@fg-server2
---

# Why

Plan 261216-1419-land-never-drops-conflicting-rust-edits closed with criterion 8 as its one live-proof follow-up, owned by the supervisor. The fix is on main in ae824a1cfe, but plain fgos keeps the old land behaviour until a release that contains that commit is activated, so lands made before then can still drop a hand-written edit.

# Done when

After the first activated release that contains ae824a1cfe, `plans/261216-1419-land-never-drops-conflicting-rust-edits/reports/audit-dropped-edits.py <scratch clone> ae824a1cfe..<activated commit>` has been run and shows that no land on main dropped an edit; any dropped edit it finds is restored or has its own row.

# Notes

Owner: supervisor. Run it on a scratch clone, never in the main checkout. Until that release, a lead merges main into its branch by hand before landing when a Rust file or a partly generated file conflicts. File modes are outside this check: p-qvudub6mti. Source: the plan's reports/lead-261216-1613-closing-report.md.

---
id: p-exymdhjk7h
title: "An ended head's private /tmp under ~/.cache/fgos-confinement is never cleaned, so each lead that builds or clones there leaves gigabytes behind"
status: proposed
area: agent-confinement
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-xk2w@fg-server2
---

# Why

On 2026-12-24 02:40 (+07, fg-server2) ~/.cache/fgos-confinement still held 2.7 GB for the lead cage of plan 261222-1141 (disp_1797922632635_494085eb, created 2026-12-22, no process left), and small cages from 2026-12-15 and 2026-12-16 with no process left. Leads that clone or build leave far more: the cages of plans 261224-0033 and 261224-0022 held 11 GB and 12 GB while their leads were still open. The owner markers are contract confinement-resource-ownership.v2, and judge_confinement_orphans in packages/execution/engine/src/confinement/cleanup/orphans.rs says a version 2 (attempt) marker is adopt's and does not judge it, so by that rule fgos doctor --fix does not list them. A lead could not delete its own clones either: the main-checkout delete guard refused it (event a8d22331a96012e1).

# Done when

After a head or worker attempt has settled and its process is gone, its private tmp directory is removed by the component that owns it on that component's normal path, with no doctor run; a live attempt's directory and a kept credential home are never removed. The owning confinement cleanup test covers a settled version 2 private-tmp with content.

# Notes

Read from code and disk only: which step should remove a version 2 private tmp after settle, and why it did not here, was not traced. Disk was not short at the time (236 GB free). The first text of this row wrongly called the 261224-0033 lead ended; corrected in the same wake. Related: p-7svdtjfsij, p-a3xszdeil5.

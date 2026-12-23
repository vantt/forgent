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

Stopping a lead normally removes its private /tmp: on 2026-12-24 stopping the lead of plan 261224-0022 removed its 12 GB cage. A cage whose run supervisor died without that step stays. On 2026-12-24 02:40 (+07, fg-server2) ~/.cache/fgos-confinement still held 2.7 GB for the lead cage of plan 261222-1141 (disp_1797922632635_494085eb, created 2026-12-22 13:57, no process left; the machine rebooted at 23:56 that day), and small cages from 2026-12-15 and 2026-12-16 with no process left. The owner markers are contract confinement-resource-ownership.v2, and judge_confinement_orphans in packages/execution/engine/src/confinement/cleanup/orphans.rs says a version 2 (attempt) marker is adopt's and does not judge it, so by that rule fgos doctor --fix does not list them.

# Done when

A private tmp directory whose attempt ended without its own cleanup (a killed supervisor, a reboot) is removed by the component that owns it on that component's normal path, with no doctor run; a live attempt's directory and a kept credential home are never removed. The owning confinement cleanup test covers such a version 2 private-tmp with content.

# Notes

Read from code and disk only. That the reboot orphaned the 2.7 GB cage is an inference from the times; why adopt did not remove it was not traced. Disk was not short (236 GB free). The title and first text said cages are never cleaned; that was wrong and is corrected here: only cages whose attempt ended uncleanly stay. Related: p-7svdtjfsij, p-a3xszdeil5.

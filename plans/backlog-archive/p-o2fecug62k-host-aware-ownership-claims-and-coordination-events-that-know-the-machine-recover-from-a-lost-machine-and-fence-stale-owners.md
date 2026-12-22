---
id: p-o2fecug62k
title: "Host-aware ownership: claims and coordination events that know the machine, recover from a lost machine, and fence stale owners"
status: wontfix
statusC: dropped
priority: P2
area: work-state
workType: task
created: 2026-12-21
createdBy: shaper:fgos-z5zu@fg-server2
---

# Why

Only plan/discussion claims know the machine and they stay stuck forever when the holding machine dies; land does not check who holds the claim, so a machine that lost it can still land; the coordination event queue has no owner machine, so two supervisors can handle one event and a dead machine's events block supervisor done. Evidence: plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md section 3 (V1-V12, S1-S11).

# Done when

The acceptance criteria of the settled discussion ds-czb3fvckeo hold: epoch-carrying signed claim through one door, land refuses claim-lost, stale-epoch item events are not counted, a presence ref per machine on the existing timers, takeover after T by a surviving supervisor plus handoff and machine retire, coordination events carry an owner machine.

# Notes

Shaped in discussion:ds-czb3fvckeo (D1-D5). The fast liveness signal over the fgosd connector is out of scope (ds-64l3h22msc).

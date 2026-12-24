---
id: p-74ilc4hyxc
title: A head starts other heads from its own old fgOS release instead of the active one
status: proposed
area: runner
workType: bug
created: 2026-12-24
createdBy: supervisor:fgos-l44x@fg-server
---

# Why

On 2026-12-24 two supervisor sessions inherited release 556fe8f6 from the secretary's session, which was started before a newer release was activated, and could not read the work-item record. `fgos slots` at 08:23 (+07) still listed the secretary, one lead and two shapers under `heads.stranded`, running releases older than the active 1ac73e72.

# Done when

A head started from a session on an older release runs the release activated for the project, and a test proves it.

# Notes

Reported by the supervisor wake of 2026-12-24 08:15, friction class head-runs-superseded-release. That wake could not open this row, because its old release still asked for the retired priority field.

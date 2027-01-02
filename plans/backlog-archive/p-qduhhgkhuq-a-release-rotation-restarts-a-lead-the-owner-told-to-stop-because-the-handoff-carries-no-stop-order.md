---
id: p-qduhhgkhuq
title: A release rotation restarts a lead the owner told to stop, because the handoff carries no stop order
status: done
statusC: done
area: session-host
workType: task
created: 2026-12-26
createdBy: agent:claude-onxd@fg-server2
---

# Why

On 2026-12-26 on fg-server2 the owner had told the lead of plan 261226-1756-store-fast-front to stop. A release was activated at 20:56, the session was rotated with rotation: release, and the successor was opened with an order to continue the plan. The handoff file 261226-1406-cmd17982.md records no stop. The owner had to stop it a second time.

# Done when

A head the owner stopped is not opened again with an order to continue, by a release rotation or a wake, until the owner or the secretary resumes it, and an owning test proves it.

# Notes

Evidence: the lead session answer at about 21:07 and the handoff file under .fgos/runtime/session-rotation/lead-forgent-261226-1756-store-b5065. Not checked: where the first stop order was given. Related: p-jdgpyuidop (rotation loses a conversation).

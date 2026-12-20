---
id: p-f7i2dktbjg
title: Keeper restarts the lead of a plan whose only unfinished phase is parked
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-fs3fn3enlo
created: 2026-12-18
createdBy: supervisor:fgos-nlef@fg-server2
---

# Why

On 2026-12-18 the keeper started the lead of plan 261217-2009 twice (04:25Z, again before 04:28Z), although phase 1 was done and phase 2 was parked under owner decision C. The restarted lead only re-confirmed the park and went idle, and the supervisor stopped it again. This uses a lead slot and an account on a machine with little free disk, and it goes against an owner order.

# Done when

The keeper starts no lead for a running plan whose every unfinished phase is parked; a test covers a plan with done plus parked phases.

# Notes

Seen in supervisor wake reports plans/reports/supervisor-261218-1100-wake-macos-leads-running.md and plans/reports/supervisor-261218-1136-wake-2009-lead-stopped-decision-c.md. A related gap: plan 261217-2011 cannot be parked at all because its phases are unknown-item (help event 41f4161510b31b0a).

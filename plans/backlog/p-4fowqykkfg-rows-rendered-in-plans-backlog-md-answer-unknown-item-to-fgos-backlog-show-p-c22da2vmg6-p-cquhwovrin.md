---
id: p-4fowqykkfg
title: Rows rendered in plans/backlog.md answer unknown-item to fgos backlog show (p-c22da2vmg6, p-cquhwovrin)
status: proposed
priority: P2
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-20
createdBy: supervisor:fgos-wwor@fg-server2
---

# Why

On 2026-12-20 a shaper and the supervisor both got unknown-item from fgos backlog show for p-c22da2vmg6 and p-cquhwovrin, while plans/backlog.md lists both as proposed and their prose files exist (p-c22da2vmg6 came in with the imported-rows batch 1195541ad1). A sample of 91 of the 1352 rendered ids found no other missing ones. The render shows rows the event record does not hold, so L3 (truth in the store, the file is a view) is broken for these rows, and any head that reads a row through the door is refused.

# Done when

Every id the render lists answers fgos backlog show, or the render stops listing ids the store does not hold, and a check catches a new divergence.

# Notes

Raised from shaper help events 36ad941d8ff5b469 and 6f5da54f79f775d0 (head:shaper-ds-sknrxghtdg). Other ids that shaper asked for (p-configdefa, p-coordinati, p-descriptor, p-instructio) are truncated slugs, not real ids. Supervisor wake report: plans/reports/supervisor-261220-1336-wake-quiet-release.md.

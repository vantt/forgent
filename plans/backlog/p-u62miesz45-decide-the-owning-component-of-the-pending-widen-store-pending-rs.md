---
id: p-u62miesz45
title: Decide the owning component of the pending-widen store (pending.rs)
status: proposed
priority: P3
area: work-item
workType: task
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

After land-trunk-transaction-only the pending-widen store still lives in supervision while the work-item checkpoint writes the widens: two components share one job.

# Done when

The store lives in one owning component, recorded in its spec and the component authority model, and fgos authority check passes.

# Notes

Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.

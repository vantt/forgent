---
id: p-qb37myl7xp
title: A plan claim takes a holder that is not a possible head role, so the keeper fails on a live lead
status: proposed
area: supervision
workType: task
created: 2026-12-30
createdBy: supervisor:fgos-c7bq@fg-server
---

# Why

On 2026-12-30 a lead was started by hand under the shortened name forgent-261229-1144-on-demand and claimed its plan as head:lead-forgent-261229-1144-on-demand-observer. That name has 38 characters, over the 32 a head name may have, and no session holds it. The portfolio reads the claim holder as the plan's lead (packages/supervision/rust/src/portfolio.rs, plan.lead = facts.holder), so the keeper read the live lead as gone, tried to start it again under the impossible name, and its whole pass ended with keeper-failed:bad-name.

# Done when

fgos backlog claim refuses, before it pushes the claim ref, a holder of the head:<persona>-<name> shape whose name breaks the head name rule, and the refusal names the caller's own live head role when it has one; holders of other shapes (lead:<LANE>, an owner session) still pass. A test covers the refused and the accepted shapes.

# Notes

Repaired by hand that day with fgos backlog claim --advance to the live role. Related: p-c7gfuefuoj (one failed start ends the whole keeper pass) is why the effect was wide.

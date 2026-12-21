---
id: p-7fdjwopmmw
title: "Gateway follows the Work retirement: rebind its Work MCP tools to fgos backlog and drop goalTier"
status: wontfix
statusC: dropped
priority: P1
area: fgos-gateway
workType: task
created: 2026-12-10
createdBy: supervisor:fgos-qfo5@fg-server2
---

# Why

Plan 261125-2137 phase 10 retires fgos goal and the goalTier field of Work. apps/fgos-gateway is outside that plan (its gateway owner, discussion ds-64l3h22msc, is paused). Once phase 10 lands, list_work, submit_work, get_work and move_work in apps/fgos-gateway/src/mcp.rs still bind the retired Work verbs, and post_work in apps/fgos-gateway/src/gateway.rs passes ('goalTier','--goal-tier'), so a PATCH /work/:id whose body carries goalTier fails as a whole on an unknown flag.

# Done when

The four gateway MCP Work tools call fgos backlog; gateway.rs no longer maps goalTier to --goal-tier; a gateway test proves a work update with the old field no longer fails the whole request, or the field is refused by name.

# Notes

Raised by the lead of plan 261125-2137 as help event 35a523726b8d5ef0 (phase 10 step 8 host step). Land it right after phase 10 lands, or before.

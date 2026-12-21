---
id: p-77sfl6uiyu
title: "One value order: backlog query ready uses the supervision pull order, extended by six value criteria, and explains each pick"
status: done
statusC: done
priority: P1
area: supervision
workType: task
source:
  - discussion:ds-sknrxghtdg
dependsOn:
  - p-e6l64hhbvn
  - p-ufct7fpugf
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-20
createdBy: shaper:fgos-iz57@fg-server
---

# Why

Owner, 2026-12-20 (discussion ds-h3mryszto4 §3 points 13-15, 24-25): pick the next work with the best value and impact. Two orders answer the same question today: packages/supervision/rust/src/pull_order.rs uses the key chain (P0, flow-blocker, goal-less slot, goal rank, age) while packages/work-item/rust/src/query/ready.rs sorts by created then id, against the work-state spec.

# Done when

backlog query ready and the supervisor's pull give the same order from one function; the order extends the key chain with the six criteria agreed by the owner (goal and rank, mission, product priority, impact on the goal's Done-when and unblocks, cost of waiting, effort and risk) without a stored score; each pick carries a one-line reason.

# Notes

Shaped in discussion ds-sknrxghtdg (split from ds-h3mryszto4 on 2026-12-20). Depends on the goal chain (discussion ds-paus4buons); uses the typed edge graph of ds-h3mryszto4 when it lands.

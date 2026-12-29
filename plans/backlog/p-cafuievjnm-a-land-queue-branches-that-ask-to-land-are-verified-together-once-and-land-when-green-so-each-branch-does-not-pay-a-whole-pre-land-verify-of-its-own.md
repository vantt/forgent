---
id: p-cafuievjnm
title: "A land queue: branches that ask to land are verified together once and land when green, so each branch does not pay a whole pre-land verify of its own"
status: proposed
area: land-workflow
workType: task
source:
  - discussion:ds-manamp7ukt
created: 2026-12-29
createdBy: agent:claude-o66y@fg-server2
---

# Why

Measured on fg-server2 from 2026-12-27 to 29: 19 coding verify runs took 14.1 hours, the machine has one verify seat, and a single run has taken 40 to 110 minutes, so every branch waits behind the others and then pays its own run. The land door itself costs little (68 lands, 0.4 h) and already serialises. On 2026-12-28 the store session landed another branch inside its own batch with one verify for both, by hand.

# Done when

(1) A head asks to land and does not wait: the branch enters a queue. (2) Branches waiting together are merged and verified once; green lands them all and tells each head. (3) Red is attributed without running every branch again when the failing tests point at one branch, and the others still land. (4) No branch waits for a batch to fill. (5) The verify evidence each land cites is the one of the batch it landed in.

# Notes

Owner asked 2026-12-29 to open this and do it later. Order: after false reds are gone (p-ytwruswjbk, p-dsitfzygc6) and each worktree has its own build directory (p-7uqio5zlge), because a flaky red on a batch costs more than on one branch. Look first at what exists: the land door's merge slot, verify tickets, the store session's hand batching. Related: p-ly3lpnt4xk.

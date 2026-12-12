---
id: p-yiowsownsw
title: fgos git recover, a planner's discussion claim and backlog add wait for the merge slot instead of refusing merge-slot-busy within seconds
status: done
priority: P1
area: git
created: 2026-12-05
createdBy: supervisor:fgos-yvha@fg-server2
---

# Why

On 2026-12-05, between 20:00 and 20:45 local time, lead 0611 landed branches back to back. 'fgos git recover' answered every interrupted land with kept: merge-slot-busy; 'fgos session start planner --name ds-qboehybkhj' was refused with merge-slot-busy on its discussion claim; and 'fgos backlog add' was refused merge-slot-busy after waiting 5 s. A 25-minute retry loop found no gap between lands. The keeper's own planner start for the same settled discussion ended in a needs-judgement round-cap. Land waits on the slot up to BUSY_CEILING_MS; these doors do not, so they starve while lands queue.

# Done when

1. 'fgos git recover' waits for the merge slot (up to the busy ceiling land uses) before it judges a land operation, and answers merge-slot-busy only after that ceiling. 2. A planner or shaper discussion claim and 'fgos backlog add' wait for the slot the same way. 3. One owning proof per door shows that a busy slot freed within the ceiling leads to the operation running, not a refusal.

# Notes

Evidence: plans/reports/supervisor-261205-2001-wake-drain.md; supervisor event f42aca764a0467ca (round-cap); ticket c-50745-1796475333645; backlog add refusal naming holders 'fgos land' and 'git gc.auto=0'. Related: p-owuhoifa2p (land candidates and disk), plan 261205-0611 phase 10 (supervisor catch-up under the slot).

2026-12-12, plan 261207-1719-speed-stability-umbrella: d0c9caa403: fgos git recover waits for a held merge slot up to the land ceiling; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).

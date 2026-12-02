---
id: p-4gmuyocd76
title: The two-plan owner cap is enforced by the admission door, not only by the standing-orders file
status: done
priority: P2
area: supervision
created: 2026-12-02
createdBy: supervisor:fgos-4or7@fg-server2
---

# Why

Owner order 2026-12-01 12:50 caps running plans at two in total (disk filled with four leads), but supervisor.maxLeads stays 4, so the wake door admits past the cap in priority order. On 2026-12-02 it tried P2 plan 261202-1059 beside tier 0 while plan 1206 was the intended second; the supervisor had to hold 1059 by hand with blockedBy (a9f0796a6d).

# Done when

With two plans running on this project, the wake door holds every further ready plan with a hold code, without any per-plan blockedBy edit, and the cap's value lives in one config key.

# Notes

Likely just supervisor.maxLeads: 2 in project config, if the owner allows that config change; check whether a parked plan with no lead (261127-1003) should count. Related: a ready plan citing a done backlog row cannot be admitted (drift-done-item-plan-running, hit twice: 1247 on 2026-12-01, 1206 on 2026-12-02); a planner should reopen the row when the plan goes ready. Evidence: plans/reports/supervisor-261202-1135-wake-drain.md.
2026-12-02: plan 261202-1740, commit 348bbcd298: admission holds past supervisor.maxLeads with held-max-leads; waits on the host step fgos config set supervisor.maxLeads 2.

Done 2026-12-03 by plan 261202-1740-ops-blockers-the-five-faults-that-stall-the-machine, landed in 176ffe729a and 4f38b455f1.

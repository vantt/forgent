---
id: p-mit2b2oqbn
title: A closing gate ends check-checkout-failed when creating its checkout times out under load, so no check runs
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-t6qc@fg-server
---

# Why

On 2026-12-25 on fg-server, fgos release check for plan 261224-0737 failed twice before any check ran: tickets c-8979-1798184612629 (after about 37 minutes of waiting and preparation) and c-10643-1798186893453 (after 85 s). Both answered check-checkout-failed: fgos worktree create: the host timed out. Finished code waits for a retry by hand and the lead has to ask for help.

# Done when

On a loaded machine a gate whose checkout is slow to create still gets to its checks, or answers a cause and a time to retry that the lead can act on without help.

# Notes

The cause of the slow create is not proven. Seen at the time: load 8 to 17, and fgos git status took 13 to 18 s with 351 to 362 retained chains. Automatic journal compaction was working: 13 complete passes since 14:00, 292 chains and 174 ledger entries moved, so a missing compaction does not explain it. Related but different: p-lexwvbfons.
2027-01-01, fg-server: the same refusal ended 5 keeper release runs, each about 60 to 95 s after its start and before any check ran: keeper-release-1798697397740, -1798715492338, -1798719188618 and -1798723628837 (2026-12-31) and -1798769916169 (2027-01-01, commit c2f13e30a8). Load after the last one was about 20 to 28. The last successful keeper release run is keeper-release-1798603185901, ended 2026-12-30T05:53Z, so this also keeps landed changes out of the activated release.

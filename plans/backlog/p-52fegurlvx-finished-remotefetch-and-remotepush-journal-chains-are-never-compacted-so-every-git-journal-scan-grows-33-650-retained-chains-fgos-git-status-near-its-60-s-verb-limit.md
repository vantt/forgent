---
id: p-52fegurlvx
title: Finished RemoteFetch and RemotePush journal chains are never compacted, so every git journal scan grows (33,650 retained chains, fgos git status near its 60 s verb limit)
status: done
priority: P1
area: git
created: 2026-12-05
createdBy: lead:fgos-g64z@fg-server2
---

# Why

On 2026-12-06 00:4x on fg-server2 the git journal held 33,650 finished chains: RemoteFetch 20,617 and RemotePush 3,210 (cause 'finished transfer, pin not released'), WorktreeCreate 3,772, WorktreeRemove 3,692, RefUpdate 933, RefDelete 710, Land 706; ledger 103,460 entries with the capacity warning on. fgos git compact drains only finished Worktree and Refs chains, so the remote-transfer chains, 71% of the total, stay forever. One fgos git status costs about 2.2 million statx, 2.6 million read and 890,000 openat calls and 36-59 s, so a head's socket read of git status (plan 261205-0611 criterion 7) hits verb-timeout at 60 s under normal load. Every operation that needs a full journal scan pays the same growing cost.

# Done when

A finished RemoteFetch or RemotePush chain leaves the scanned journal through an existing housekeeping door (fgos git compact or the transfer's own settle), with the rule written in the git spec first; a test at the lowest layer drains a backlog of finished transfer chains and keeps recovery of an interrupted transfer; fgos git status on this repository answers well inside the 60 s verb limit.

# Notes

Evidence: lead of plan 261205-0611-stabilize-land-door-gate-and-reads, strace -c of fgos git status on release sha256:5b86fba9; status lists are bounded since a980376be6, the scan cost is not. Related done rows: p-djrgdijd2c (Worktree and Refs compaction), p-yx3a7mmhz6 (ledger archive).

2026-12-12, plan 261207-1719-speed-stability-umbrella: 4775f40977 and e00a52e1b9: finished transfer chains leave the journal on compaction (6027 drained), fgos git status 34 s to 13.8 s; the rest to 10 s is owner-accepted debt (q-mnivqg6lfd A), its own row asked of the secretary; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).

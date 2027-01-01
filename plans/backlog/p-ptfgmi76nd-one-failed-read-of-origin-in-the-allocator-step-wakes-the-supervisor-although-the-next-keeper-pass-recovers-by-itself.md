---
id: p-ptfgmi76nd
title: One failed read of origin in the allocator step wakes the supervisor, although the next keeper pass recovers by itself
status: proposed
area: supervision
workType: task
created: 2027-01-01
createdBy: supervisor:fgos-sbfh@fg-server2
---

# Why

On 2027-01-01T19:00:13Z the keeper's allocator step failed with claim-git-unavailable detail=remote-advertisement-failed and raised needs-judgement on seat:allocator, which started a supervisor head. The next pass ran the allocator normally with nobody acting. The same keeper log holds 8 passes with remote-advertisement-failed, so this wake will repeat, and each one costs a whole supervisor session.

# Done when

A single transient origin failure in the allocator step raises no supervision event when the next pass succeeds, and a failure that persists over several passes is still raised once, with its code and detail.

# Notes

Evidence: .fgos/runtime/scheduler/keep.log on fg-server2, steps ms allocator=582 on the failed pass and allocator=15789 on the next one that ran; event a9ab8d8d04f3bdbf, judged a false wake. Related plan: 261226-1826-allocator-ledger-and-board.

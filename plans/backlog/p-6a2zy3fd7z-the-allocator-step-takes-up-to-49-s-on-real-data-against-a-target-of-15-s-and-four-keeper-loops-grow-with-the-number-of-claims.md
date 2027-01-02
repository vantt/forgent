---
id: p-6a2zy3fd7z
title: The allocator step takes up to 49 s on real data against a target of 15 s, and four keeper loops grow with the number of claims
status: proposed
area: supervision
workType: task
discoveredFrom: p-6l2wynngvu
created: 2027-01-02
createdBy: lead:fgos-yotg@fg-server2
---

# Why

In rehearsal stage 3 run 2, 90 of about 470 keeper runs had an allocator step over 15 s, 49.0 s at most; 60 s was the stop limit. A slow step delays every start and wake of that keeper run.

# Done when

The parts of the allocator step are measured on real data, and over one day on fg-server2 the step stays under 15 s in at least 95 of 100 runs, or the target is changed with a reason.

# Notes

Loops that grow with the data and were left alone: row_discussion_statuses (an origin read per row claim), still_ended (a record read per ended claim), after_claim (a ledger settle per release), holds::covering in the pause step (facts per halted entry). Numbers: plans/261226-1826-allocator-ledger-and-board/reports/rehearsal-270102-0757-stage-3-run-2-result.md.

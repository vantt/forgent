---
id: p-7jcyp2jk4c
title: Set measured thresholds for the door's search-again and near-copy checks so that they may return a change instead of only recording it
status: proposed
area: doc-writer-door
workType: task
discoveredFrom: p-ixrbglli5o
created: 2027-01-02
createdBy: lead:fgos-ukqt@fg-server
---

# Why

Criterion 25 of plan 261127-1003-h2-step2-core-write-door, marked debt-ok and not met at its close. Both checks run at `record`. On 60 sampled real edits search-again did not find the edited document in 18, and the first reading by hand of its would-be returns gave 0 right of 3; near-copy has never fired. There is no data to set a threshold from.

# Done when

The would-be returns of both checks on real commits are marked right or wrong, a threshold is chosen from that count, and each check is set to `return` or the row records why it stays at `record`.

# Notes

Needs p-qe625r5p53 first (the record keeps no returned paths) and the commit records the two-week measurement of the door collects. Never refuse a commit for a likeness score alone (criterion 21).

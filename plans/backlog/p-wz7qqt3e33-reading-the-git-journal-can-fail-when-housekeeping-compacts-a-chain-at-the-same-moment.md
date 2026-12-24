---
id: p-wz7qqt3e33
title: Reading the Git journal can fail when housekeeping compacts a chain at the same moment
status: proposed
area: git
workType: bug
discoveredFrom: p-fkbm6ao62y
created: 2026-12-24
createdBy: planner:fgos-sknx@fg-server2
---

# Why

Wal::retained (packages/git/rust/src/wal.rs) checks the ledger for an id, then opens its operation directory and returns any error. A chain compacted between the two steps makes the reader fail, although nothing is wrong; scan re-checks the ledger in that case and retained does not. Ref, transfer, land and publication admission read through it, so one of them could be refused once and succeed on retry. Seen by reading the code, not reproduced.

# Done when

retained re-checks the ledger when a chain disappears under it and skips a compacted one, a really corrupt chain is still refused, and a test in packages/git proves both.

# Notes

Found by the reality check of plan 261224-0717-git-journal-drains-finished-transfers, which adds about 2,800 compactions a day and so makes the case likelier.

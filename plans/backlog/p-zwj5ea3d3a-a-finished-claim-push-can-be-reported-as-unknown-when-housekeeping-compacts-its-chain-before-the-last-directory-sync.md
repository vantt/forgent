---
id: p-zwj5ea3d3a
title: A finished claim push can be reported as unknown when housekeeping compacts its chain before the last directory sync
status: proposed
area: git
workType: task
discoveredFrom: p-fkbm6ao62y
created: 2026-12-24
createdBy: lead:fgos-f2gh@fg-server2
---

# Why

append_checked (packages/git/rust/src/wal.rs) makes the outcome record visible and only then opens the operation directory by path to sync it. The Remote port holds nothing that keeps the housekeeping drain out. If the drain compacts the chain in that gap, the sync fails with not-found and an acknowledged push is reported as remote-outcome-unknown, although origin took it. The ledger keeps the right outcome. Branch and remote-tracking transfers already had this gap; plan 261224-0717-git-journal-drains-finished-transfers extends it to claim and presence transfers. Found by reading the code, not reproduced; the gap must outlast a synced ledger write, so it is very unlikely.

# Done when

An append whose outcome is already visible and whose chain was compacted meanwhile answers with the recorded outcome instead of an error, a real sync failure is still reported, and a test in packages/git proves both.

# Notes

Related: p-wz7qqt3e33, the same housekeeping racing a reader.

---
id: p-jols3icxai
title: The keeper's journal sweep has no test joining its stamp to the Git pass, and one wal.rs comment is stale
status: proposed
area: git
workType: task
discoveredFrom: p-djw435fsb4
created: 2026-12-24
createdBy: lead:fgos-u7to@fg-server2
---

# Why

In apps/fgos/src/wiring/git_housekeeping.rs the stamp tests use a fake pass, and the Git crate tests set overdue by hand. If sweep_journal passed overdue=false or no ledger budget, every test would still pass. The comment on retained_entry_count in packages/git/rust/src/wal.rs calls the directory count the trigger of housekeeping; it is now one of two.

# Done when

One keeper-run test shows that an uncrowded journal with an aged remote receipt is archived, and fails when sweep_journal drops the overdue input. The comment says one trigger.

# Notes

Found by the review of commit 12f37d6253, both P3. apps/fgos/tests/supervision_verbs.rs is a likely home for the test. Do the comment in the same change, or in any earlier change of wal.rs.

---
id: p-42y2bz3c6r
title: Claim and presence transfer receipts stay in the scanned Git ledger for 30 days, while other transfer receipts leave after 6 hours
status: proposed
area: git
workType: task
discoveredFrom: p-fkbm6ao62y
created: 2026-12-23
createdBy: lead:fgos-mmgt@fg-server2
---

# Why

Once the drain fix of row p-fkbm6ao62y lands, every finished claim-* chain becomes a ledger entry. ledger_archive_age (packages/git/rust/src/incidents.rs) archives a remote-* receipt after 6 hours and every other entry after 30 days (owner decision of 2026-12-13, q-4zr5injz7v), so claim-* receipts get 30 days although their ids are never reused either. Measured 2026-12-24 on fg-server2: about 2,850 claim-* chains in one day. That projects to about 86,000 entries in 30 days, close to the 100,000 capacity warning and far below the 1,000,000 scan bound. This is a projection, not a measured ledger size.

# Done when

The owner has decided whether claim and presence transfer receipts take the 6-hour age, and the ledger of a machine running the drain fix is measured to stay under the capacity warning over a full archive period. The owning test for the archive ages in packages/git/rust/tests/incidents.rs shows the chosen rule.

# Notes

Changing the age changes an owner decision, so ask first. Extending the prefix is not enough: the drain fix makes remote- mean 'Publication's own'.

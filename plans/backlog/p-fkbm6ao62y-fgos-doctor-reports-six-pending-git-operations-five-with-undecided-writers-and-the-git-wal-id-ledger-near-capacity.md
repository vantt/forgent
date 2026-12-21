---
id: p-fkbm6ao62y
title: fgos doctor reports six pending Git operations, five with undecided writers, and the Git WAL id ledger near capacity
status: proposed
priority: P2
area: git
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-o7kh@fg-server2
---

# Why

A periodic review on 2026-12-09 read fgos doctor --json (git-operation-journal, git-incidents): 6 pending Git operations, 5 with undecided writers, and the WAL id ledger at 116,989 entries (37,534 KiB, about 233 days left). Pending operations with undecided writers mean some Git writes were never settled; the ledger only grows despite p-yx3a7mmhz6.

# Done when

The git component's own verb reports and settles the pending operations (none undecided), and the ledger has a bound or archive path that keeps it under capacity.

# Notes

Supervision event 438d6cfc0f821659. Related: p-yx3a7mmhz6 (done), p-7y75kf54rh.

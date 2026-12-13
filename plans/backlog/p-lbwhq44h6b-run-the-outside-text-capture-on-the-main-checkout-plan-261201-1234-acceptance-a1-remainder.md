---
id: p-lbwhq44h6b
title: Run the outside-text capture on the main checkout (plan 261201-1234 acceptance A1 remainder)
status: proposed
priority: P1
area: packaging-distribution
workType: task
created: 2026-12-10
createdBy: supervisor:fgos-o7qx@fg-server2
---

# Why

Plan 261201-1234 was marked done (commit a3b7a487dd) while its core criterion A1 was still waiting on host step 11: the capture on the main checkout never ran, and owner question q-dwz6opetly was cancelled as moot when the plan went done. Until it runs, the main checkout's outside text stays unheld.

# Done when

fgos internal outside-text capture --root <main checkout> has run on the main checkout, a following scan reports 0 unheld units, and the result is recorded in the plan's closing.md row A1.

# Notes

Needs a head-permission row or an unconfined session; the lead raised it as coordination-help c5cea662f33a0ac1. Source: closing.md row A1.

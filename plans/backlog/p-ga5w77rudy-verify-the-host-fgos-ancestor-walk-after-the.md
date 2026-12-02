---
id: p-ga5w77rudy
title: "Verify the host `.fgos` ancestor walk after the host-binary resolver became one authority (process, priority low; source: HARDEN ledger hand-off `plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`, ledger row H17)"
status: done
priority: P3
area: process
created: 2026-11-21
---

# Why

The resolver is one authority now, but the `.fgos` ancestor walk was never checked on its own.

# Done when

The walk is read or tested and shown to resolve through one door (or a defect is filed); ledger row H17 closes with that evidence.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done 2026-12-02 by plan 261202-0538-tier-0-process-and-shared-leaves-one-door, landed in c1a8834058.

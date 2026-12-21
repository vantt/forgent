---
id: p-v5kfqaiq43
title: Some shipped text still says a land carries pending portfolio files, but only fgos backlog checkpoint does
status: proposed
priority: P3
area: work-item
workType: task
discoveredFrom: p-ruv3qjcgpj
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-anqr@fg-server2
---

# Why

Since plan 261215-1220-land-trunk-transaction-only, fgos land renders nothing and fgos backlog checkpoint renders and lands pending rows. Three places on main abc3676cae still tell the old story: the next hint of backlog add in packages/host-runtime/contracts/command-manifest.json:3263 (shown to every caller), core/skills/_shared/plan-contract.md:70 and the comment at packages/supervision/rust/src/pending.rs:218. A caller who follows the hint waits for a land that never writes the row.

# Done when

The three places name fgos backlog checkpoint, the rendered copies of the skill are regenerated, and a search for 'next portfolio land' and 'next land that touches' in apps, packages, core, domains and docs/platform finds no current-fact use.

# Notes

Found by the review of plan 261216-1503-rows-duplicate-threshold-measured-with-advice; outside that plan's footprint.

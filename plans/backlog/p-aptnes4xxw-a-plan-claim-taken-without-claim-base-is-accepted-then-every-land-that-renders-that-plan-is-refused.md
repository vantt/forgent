---
id: p-aptnes4xxw
title: A plan claim taken without --claim-base is accepted, then every land that renders that plan is refused
status: proposed
priority: P2
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-16
createdBy: supervisor:fgos-mwes@fg-server2
---

# Why

`fgos backlog claim plan:<dir> --holder <role>` records an empty base when --claim-base is left out. The plan contract gate requires a base while the plan is running, so the next land that renders the plan fails with `base is required when status is running`, and it fails for every lead on the machine, not only the one that claimed. Seen on 2026-12-16 on two plans: 261213-0816-land-and-run-fail-early-visible (its lead corrected its own claim) and 261213-0816-fast-lane-and-unblocking, whose empty base blocked the first plan's last land until the supervisor set it. The wake door passes a base (packages/supervision/rust/src/wake.rs, record.claim), so only claims made by hand are affected.

# Done when

A claim on a plan with no base, and no earlier base to carry over, is refused at the claim door with a message naming --claim-base, or the door fills the base itself; a test of the claim door shows it. A discussion claim still works without a base.

# Notes

Repair for a claim that already has an empty base: `fgos backlog claim plan:<dir> --holder <same holder> --advance --claim-base <sha>`. The earlier base can be read from the frontmatter of the committed plan.md. Claim door: apps/fgos/src/wiring/backlog_host.rs.

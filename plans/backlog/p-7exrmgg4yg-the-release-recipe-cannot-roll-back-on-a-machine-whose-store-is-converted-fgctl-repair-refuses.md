---
id: p-7exrmgg4yg
title: "The release recipe cannot roll back on a machine whose store is converted: fgctl repair refuses"
status: todo
statusC: in-flight
area: packaging-distribution
workType: task
created: 2026-12-28
createdBy: planner:fgos-uz24@fg-server2
---

# Why

The recipe of this repository names `fgctl repair` as its rollback. Since e5a9c392e0 (2026-12-27) `admit_repair` in packages/distribution/rust/src/store_form.rs refuses every clone whose store is in the database form, and fg-server2 is in that form (its fgos/events/store.json says v 2). So a release whose probe fails stays active. The refusal text tells the reader to run `fgos events revert-conversion`, which would take the live store back to files in the middle of an incident. Read from code, not run.

# Done when

On a scratch clone with a converted store, a release run whose probe fails goes back to the previous release that can read the database, with the store unchanged, and a test proves it; the refusal text no longer proposes reverting the store when the previous release can read it.

# Notes

Found by a reader of plan 261226-1826-allocator-ledger-and-board. A likely way: go back with `fgctl upgrade --from <previous release path>`, which `admit` allows when that release reads the database. `release` is a protected config key, so changing the recipe needs the owner.

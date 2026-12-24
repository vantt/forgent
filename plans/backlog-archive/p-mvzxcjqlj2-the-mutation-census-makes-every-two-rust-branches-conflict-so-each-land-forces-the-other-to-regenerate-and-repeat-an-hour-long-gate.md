---
id: p-mvzxcjqlj2
title: The mutation census makes every two Rust branches conflict, so each land forces the other to regenerate and repeat an hour-long gate
status: done
statusC: done
priority: P2
area: git
workType: task
discoveredFrom: p-ruv3qjcgpj
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-anqr@fg-server2
---

# Why

packages/git/contracts/mutation-census.v1.json stores one payloadDigest and a sha256 per Rust file. Land no longer regenerates it, so a branch must carry its own copy, and any other Rust land changes the same digest line. On 2026-12-16 plan 261216-1503 had to take main in and regenerate three times although main never touched its other 12 files, and the pre-land doctrine then requires the closing gate again (51 and 60 minutes per run). Branches that land without regenerating leave the census on main stale: at 04d9fba391 the regeneration also corrected 12 hashes of files the plan never touched.

# Done when

Two branches that change different Rust files can land one after the other without a census conflict and without repeating the full gate only because of the census, and a land cannot leave the census on main stale.

# Notes

Evidence: release checks c-24658-1797416793845 and c-27993-1797419150434. Possible directions, not decided: drop per-file hashes and the global digest from the tracked file, or compute the census at check time.

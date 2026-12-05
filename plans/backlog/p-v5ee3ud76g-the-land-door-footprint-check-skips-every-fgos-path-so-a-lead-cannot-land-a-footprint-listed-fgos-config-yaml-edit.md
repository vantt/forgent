---
id: p-v5ee3ud76g
title: The land door footprint check skips every .fgos/ path, so a lead cannot land a footprint-listed .fgos/config.yaml edit
status: done
priority: P1
area: unplaced
created: 2026-12-04
createdBy: supervisor:fgos-qtza@fg-server2
---

# Why

On 2026-12-04 the lead of 261204-1134 landed branch tiers-0-8-late-rows/p14, which carries one owner-approved land.gates entry (q-bazhsottln A) in .fgos/config.yaml. The land was refused with land-outside-footprint (ticket c-23710-1796402665358), although the plan footprint and widen e3fd4d9c31 list the file. The check at packages/supervision/rust/src/land.rs line 1639 uses matches_any, which skips .fgos paths, where the conflict check uses matches_including_store. The confined run door has the same gap. Each such phase now needs the owner to land it by hand (q-kvn3wc5dbv).

# Done when

A lead lands a branch whose footprint names a tracked .fgos/ file through its normal land door, and one test shows a footprint-listed .fgos/config.yaml edit passes while an unlisted .fgos path is still refused.

# Notes

Raised in supervision event 518bd73faa171cfa. Phase 17 of the same plan (runner.modelPolicies) will hit it too. Related: p-gnx7adt4xt (done, rules.json only).
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 9ae2ee7a65 and 32dd5f445c.

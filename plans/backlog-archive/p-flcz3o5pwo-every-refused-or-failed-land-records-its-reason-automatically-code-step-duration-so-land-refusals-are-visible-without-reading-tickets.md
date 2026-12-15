---
id: p-flcz3o5pwo
title: Every refused or failed land records its reason automatically (code, step, duration), so land refusals are visible without reading tickets
status: wontfix
statusC: dropped
priority: P1
area: supervision
workType: task
created: 2026-12-11
createdBy: agent:claude-77sg@fg-server
---

# Why

38 of 80 land tickets (2026-11-27 to 2026-12-10) ended failed, about 47%: merge-slot-busy 11, resource-recovery-required 8, cargo fmt exit-1 4, main-checkout-dirty-overlap 3, land-retries-exhausted 2 (about 1.1 h), and others. Two land-regenerate-failed refusals on 2026-12-11 (215 s, 363 s; the staged host binary hit a 60 s spawn timeout) are not in the ticket store, so the real rate is higher. Nothing records refusals today: the owner read tickets by hand and `fgos friction rank` shows none. The land door knows the code and step at the moment it ends.

# Done when

A land that ends refused or failed writes one friction record (signature = the refusal code) and one fgos.land.refusal metric (code, step reached, duration) through the existing doors, deduplicated inside a window, and a failing recorder never changes the land's answer; `fgos friction rank` can show the classes. Proof: one test in the land test file.

# Notes

Hand-written samples on 2026-12-11: friction classes land-regenerate-failed and land-refused-rate (layer git). Related: p-uykdzhkrp5 is a different row (quarantine). Branch from the agent run is not landed.

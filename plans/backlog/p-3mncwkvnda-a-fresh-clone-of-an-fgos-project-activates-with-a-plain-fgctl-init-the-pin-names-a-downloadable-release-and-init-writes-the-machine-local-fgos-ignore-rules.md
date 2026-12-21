---
id: p-3mncwkvnda
title: "A fresh clone of an fgOS project activates with a plain `fgctl init`: the pin names a downloadable release, and init writes the machine-local .fgos ignore rules"
status: proposed
priority: P3
area: packaging-distribution
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-09
createdBy: lead:fgos-lti6@fg-server2
---

# Why

A fresh clone carries a pin whose releaseVersion is not staged on the new machine, so a plain `fgctl init` cannot activate it; `test/rust-host/fgctl-init.test.mjs` activates a clone only with `fgctl init --from <staged release>`. Also, `fgctl init` writes no ignore rules for machine-local `.fgos` paths (`.fgos/runtime/`, `.fgos/installation/`, `.fgos/*.lock`), so a project that commits right after init tracks them and carries its activation into clones.

# Done when

A fresh clone activates with `fgctl init` without `--from` (the pin names a release the machine can download), proven by the clone test; a new project's init writes the machine-local `.fgos` ignore rules. How the pin names a downloadable release is an owner decision.

# Notes

Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-7lbid77g4g that is still open.

---
id: p-fzuhplcgan
title: Split the config facade and the config crate root so config ranks without exceptions
status: proposed
priority: P3
area: config
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

config keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

src/config/facade.mjs loses its held hexagon exception and packages/config/rust/src/lib.rs no longer needs its stack T2-workspace exception (the root no longer calls the git crate); the reports show no violation in config paths.

# Notes

Files listed under config in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.

2026-12-03: Code split done in plan 261202-1059; the crate-root T2 exception remains for the optional fgos-git Cargo edge; owner question q-o3phawkaug.

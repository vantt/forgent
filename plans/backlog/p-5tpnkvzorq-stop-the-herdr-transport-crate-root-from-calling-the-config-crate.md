---
id: p-5tpnkvzorq
title: Stop the herdr-transport crate root from calling the config crate
status: proposed
priority: P3
area: herdr-transport
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

herdr-transport keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

packages/herdr-fgos-common/rust/src/lib.rs no longer needs its stack T2-workspace exception and the reports show no violation in herdr-transport paths.

# Notes

Files listed under herdr-transport in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.

2026-12-03: Code split done in plan 261202-1059; the crate-root T2 exception remains for the optional fgos-git Cargo edge; owner question q-o3phawkaug.

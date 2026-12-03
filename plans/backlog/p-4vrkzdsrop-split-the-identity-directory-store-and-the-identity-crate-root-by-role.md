---
id: p-4vrkzdsrop
title: Split the identity directory store and the identity crate root by role
status: proposed
priority: P3
area: identity
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

Owner answer q-rvwbfgqkyh (A) on plan 261127-1247-component-authority-layerings: a file that mixes logic and infra breaks a hexagon or ring rule at any value, so its layering rule stays report-only and the old hand guard keeps blocking until the code is split. Measured list: plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md, section Code fixes by component.

# Done when

src/identity/directory-store.mjs loses its held hexagon exception and packages/identity/rust/src/lib.rs no longer needs its stack T2-workspace exception; the reports show no violation in identity paths.

# Notes

Layering values stay true (no relabelling to pass a rule). Measure with FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs.

2026-12-03: Code split done in plan 261202-1059; the crate-root T2 exception remains for the optional fgos-git Cargo edge; owner question q-o3phawkaug.

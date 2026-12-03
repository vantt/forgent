---
id: p-mlfz6seyx3
title: Split the holder-lock hot guard into its rule and its file adapter
status: done
priority: P3
area: holder-lock
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

holder-lock keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

src/holder-lock/hot-guard.mjs loses its held hexagon exception; the hexagon report shows no violation in holder-lock paths.

# Notes

Files listed under holder-lock in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.

2026-12-03: Done by plan 261202-1059 phase 4 (main da922d81a6).

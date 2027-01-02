---
id: p-mt5ckaxxjk
title: "Event-store config, consumers and seal coalescing: move file I/O to an adapter"
status: done
priority: P3
area: event-store
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

event-store keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

src/event-store/config.mjs, consumers.mjs and seal-coalescing.mjs lose their held hexagon exceptions; the hexagon report shows no violation in event-store paths.

# Notes

Files listed under event-store in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.

## Closing note

Landed in a0118819be, fbd494f371; full release gate green at c5e16e68e8 (release check c-21916-1796300065412). Recorded by the supervisor on 2026-12-03.

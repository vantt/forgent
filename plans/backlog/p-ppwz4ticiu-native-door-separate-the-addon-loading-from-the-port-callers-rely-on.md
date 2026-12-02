---
id: p-ppwz4ticiu
title: "Native door: separate the addon loading from the port callers rely on"
status: proposed
priority: P3
area: process
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

src/native/door.mjs both loads the shipped native addon from disk and offers the in-process port other modules call, so no single hexagon value fits it and the hexagon rule stays report-only there (q-rvwbfgqkyh A).

# Done when

src/native/door.mjs carries its true hexagon value without the held exception in components.yaml, and the hexagon report lists no edge from or to it.

# Notes

process component; see the Code fixes by component table of the layerings plan's measure-layerings-after report.

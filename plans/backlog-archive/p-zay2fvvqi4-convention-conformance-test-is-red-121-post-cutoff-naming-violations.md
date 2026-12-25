---
id: p-zay2fvvqi4
title: "convention-conformance test is red: 121 post-cutoff naming violations"
status: done
statusC: done
priority: P1
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-14
createdBy: supervisor:fgos-pqyk@fg-server2
---

# Why

Trunk red reported 2026-12-14 by plan 261213-0816-stop-self-congestion: test/scripts/convention-conformance.test.mjs 'this repository has no blocking convention violation and no post-cutoff naming violation' fails (119 pre-cutoff, 121 post-cutoff; examples under plans/backlog-archive/STR*). Seen in gates c-1902-1797221629393 and c-11032-1797225387160; every node closing gate shows it as trunk red.

# Done when

The convention-conformance test passes on main, by renaming the violating paths or by correcting the cutoff rule, with the reason recorded.

# Notes

Not caused by stop-self-congestion; no plan owns it yet.

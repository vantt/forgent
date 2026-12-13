---
id: p-6rrwwlke77
title: A lead's paths land through the request route is refused land-outside-footprint for paths that supervisor widen added to its plan on main
status: done
priority: P1
area: supervision
created: 2026-12-05
createdBy: supervisor:fgos-mhh3@fg-server2
planner: head:planner-forgent-p-6rrwwlke77
host: fg-server2-jdp2bv
---

# Why

Plan 261205-0611 widened phase 6 with four plans/backlog/p-5dp7ira76a-* and test paths (plan.md lines 77-81 on main), yet the --footprint the request route sent for ticket c-94442-1796506415392 lacked all four, so the lead's closing land was refused and, after the plan went done, a fix unit was refused plan-not-found. The supervisor had to re-land the 11 rows by hand through session write, one commit each.

# Done when

A paths or branch land by a lead carries every path that supervisor widen put in its plan on main, and a closing land of a plan that just went done is not refused for that reason; a test in the request-route footprint owner proves it.

# Notes

Seen 2026-12-06 by head:supervisor-forgent on the coordination-help event eb5c84ff0bcf4fc3. Branch stabilize-land-door-gate-and-reads/p06 tip afa4488796.

2026-12-12, plan 261207-1719-speed-stability-umbrella: d39a1319f5; the widen half did not reproduce, recorded in reports/m1-widen-repro.md (criterion 7, debt-ok); landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).

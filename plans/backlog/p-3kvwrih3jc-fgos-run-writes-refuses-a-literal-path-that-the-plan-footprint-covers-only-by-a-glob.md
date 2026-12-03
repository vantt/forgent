---
id: p-3kvwrih3jc
title: fgos run --writes refuses a literal path that the plan footprint covers only by a glob
status: done
priority: P2
area: runner
created: 2026-12-03
createdBy: supervisor:fgos-spgd@fg-server2
---

# Why

In plan 261203-0800 the run door refused --writes changelog.d/261203-0800-<name>.md and plans/backlog/p-<id>-<slug>.md although the phase footprint covered them by glob; only passing the footprint's own glob worked, costing reruns. Source: plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md, Process findings.

# Done when

fgos run --writes accepts a literal path matched by a footprint glob and refuses only paths outside the footprint, with one owning test for the glob-covered literal case.

# Notes

Raised by the tier-2 lead at plan close; recorded by the supervisor on 2026-12-03.

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 13afba10c9: a literal --writes path a footprint glob covers is accepted; when only the path (not its subtree) is covered the covering footprint entry is forwarded, so the run scope stays inside the footprint; proof test/session-host/head-request.test.mjs.

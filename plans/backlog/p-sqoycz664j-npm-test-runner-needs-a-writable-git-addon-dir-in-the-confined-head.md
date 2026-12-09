---
id: p-sqoycz664j
title: "The npm test runner finds .fgos/runtime read-only in a confined head, so no Node test runs (EROFS on git-addon)"
status: proposed
priority: P2
area: agent-confinement
created: 2026-12-09
createdBy: claude:vantt@fg-server
---

# Why

Live check on rc.15 (2026-12-08): in the confined supervisor and secretary heads, `npm test -- test/scripts/check-decision-citation-drift.test.mjs` fails with EROFS on `.fgos/runtime/git-addon/<id>/…tmp` then `git-addon-unavailable: addon not shipped on this channel` and "no test was run" (exit 1 in the supervisor, exit 0 in the secretary, which hides the failure). Outside the cage the same command passes 26 tests. A head cannot verify Node work, the claim the confinement plan's after table was meant to prove.

# Done when

In a confined head the declared npm smoke test runs and passes (26 pass), and a run in which no test ran exits non-zero.

# Notes

Evidence: plans/261208-1813-confinement-live-after-rc/reports/live-rows-supervisor.md, plans/261208-1813-confinement-live-after-rc/reports/live-rows-secretary.md, plans/261208-1813-confinement-live-after-rc/reports/no-cage-baseline.md. Closes part of p-dtvtgigpcf and p-mle4cta4rt.

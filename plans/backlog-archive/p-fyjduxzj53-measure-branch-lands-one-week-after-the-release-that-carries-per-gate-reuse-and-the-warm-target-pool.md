---
id: p-fyjduxzj53
title: Measure branch lands one week after the release that carries per-gate reuse and the warm target pool
status: wontfix
statusC: dropped
priority: P2
area: supervision
workType: task
discoveredFrom: p-e5mc27lmev
created: 2026-12-16
createdBy: lead:fgos-p77u@fg-server2
---

# Why

Criterion 17 of plan 261213-0816-land-and-run-fail-early-visible is debt-ok and can only be measured on the activated release: the plan exists because land and run failed late and threw finished work away.

# Done when

reports/land-week-measure.md in that plan directory says, from fgos.land.attempt records of one week on one machine: refusals land-regenerate-failed, land-retries-exhausted, and main-checkout-dirty-overlap or capacity-held reached after more than 60 s are under 10% of branch-land attempts; p50 of a delivered branch land is at most 150 s; the fgos.land.outside.* measures of a backlog-only branch land sum to at least 90% of its duration.

# Notes

Earliest date: 7 days after the release that carries the plan. Named debt.

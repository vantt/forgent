---
id: p-pcen5sar2j
title: workflow propose puts exercised test files into a slice's writes instead of its verify scope
status: proposed
priority: P2
area: unplaced
workType: task
created: 2026-12-20
createdBy: supervisor:fgos-grb4@fg-server2
---

# Why

workflow propose placed 760 exercised test files into a slice's writes rather than its verify scope, widening the write footprint. Reported by the lead of plan 261220-1821-fast-p-by4qglvlfb at close (help event 8c7a0b3c33206b84, main 29909d5389).

# Done when

Exercised tests land in the slice's verify scope; writes carry only files the slice changes.

# Notes

Follow-up from the same close as p-7mquufufe4.

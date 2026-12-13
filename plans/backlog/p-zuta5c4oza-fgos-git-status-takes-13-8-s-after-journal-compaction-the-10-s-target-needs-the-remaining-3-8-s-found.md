---
id: p-zuta5c4oza
title: fgos git status takes 13.8 s after journal compaction; the 10 s target needs the remaining 3.8 s found
status: proposed
priority: P2
area: git
created: 2026-12-12
createdBy: secretary:fgos-rnf7@fg-server2
---

# Why

Criterion 10 of the speed-stability umbrella set it under 10 s; compaction cut 34 s to 13.8 s (plans/261207-1719-speed-stability-umbrella/reports/m1-close.md). The owner accepted the rest as named debt.

# Done when

A profile names the slow part and, after its fix, time fgos git status on the installed release answers under 10 s, recorded with the release digest.

# Notes

Opened by secretary on request of the plan 261207-1719 lead; owner approved as named debt (q-mnivqg6lfd A).

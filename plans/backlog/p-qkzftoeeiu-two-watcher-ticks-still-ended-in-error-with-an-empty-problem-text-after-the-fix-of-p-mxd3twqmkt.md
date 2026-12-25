---
id: p-qkzftoeeiu
title: Two watcher ticks still ended in error with an empty problem text after the fix of p-mxd3twqmkt
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-ltdy@fg-server
---

# Why

Criterion 13 of plan 261220-1401-orchestration-reacts-faster needs one day in which every watcher error row names its problem. On fg-server, 2 of the 146 error ticks in the 24 hours before 2026-12-24 20:20 (+07) carry an empty fgos.watcher.problem, so the live proof fails and p-7km3tedgez cannot close.

# Done when

Every watcher tick whose outcome is error records a non-empty fgos.watcher.problem, shown by a test on the path that produced these ticks and by one day of ticks with no empty problem.

# Notes

Records: fgos.watcher.tick at 2026-12-24T00:14:43.635Z and 2026-12-24T00:19:24.543Z, both with fgos.watcher.errors=1 and fgos.watcher.unmeasured=3, so an error was counted without a line in the problems list that packages/supervision/rust/src/watcher.rs joins. The cause is not established. Query: fgos metrics query --kind fgos.watcher.tick --since -24h --by fgos.watcher.outcome --by fgos.watcher.problem --agg count.

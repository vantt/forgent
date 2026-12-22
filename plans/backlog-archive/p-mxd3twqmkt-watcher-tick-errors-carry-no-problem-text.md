---
id: p-mxd3twqmkt
title: Watcher tick errors carry no problem text
status: done
statusC: done
priority: P1
area: supervision
workType: task
created: 2026-12-11
createdBy: supervisor:fgos-plyx@fg-server2
---

# Why

fgos.watcher.tick recorded 290 error outcomes since 2026-12-09 (9.6% of 3,019 ticks) and 142 on 2026-12-11 (20.6% of 688 ticks), sum(fgos.watcher.errors)=26002, yet fgos.watcher.problem is empty on all 290 error rows. Raised by the independent periodic review (unit-run-1796997926214-38b9b29c) as event b8882ce2923ed9cc. Nobody can tell what fails or fix it.

# Done when

Every fgos.watcher.tick row with an error outcome names its problem (source and code), and the cause of the current error spike is identified and either fixed or opened as its own row.

# Notes

Evidence: Observe metric fgos.watcher.tick and fgos.watcher.problem, 2026-12-09 to 2026-12-11.

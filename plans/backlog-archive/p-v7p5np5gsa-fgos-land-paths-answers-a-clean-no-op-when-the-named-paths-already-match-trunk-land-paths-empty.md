---
id: p-v7p5np5gsa
title: fgos land --paths answers a clean no-op when the named paths already match trunk (land-paths-empty)
status: done
statusC: done
priority: P2
area: land
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-gqdg@fg-server2
---

# Why

Direct fgos land --paths calls on unchanged paths take the merge slot, sync trunk and then refuse land-paths-empty with an instability friction (9 records, 9 refs since 2026-12-13), while backlog checkpoint already treats the same answer as a clean no-op (apps/fgos/src/wiring/backlog_checkpoint.rs:910). Every such call makes other lands wait. Evidence: plans/reports/coach-261219-1810-learning-loop-land-paths-unexplained-id.md Problem 2.

# Done when

fgos land --paths with no change on the named paths returns a clean no-op answer without error or instability friction, ideally without taking the merge slot; the checkpoint special case is folded into that one behaviour.

# Notes

Coach finding, event 290f2b3fa0a20b5c. Code: packages/land/rust/src/land.rs land_paths.

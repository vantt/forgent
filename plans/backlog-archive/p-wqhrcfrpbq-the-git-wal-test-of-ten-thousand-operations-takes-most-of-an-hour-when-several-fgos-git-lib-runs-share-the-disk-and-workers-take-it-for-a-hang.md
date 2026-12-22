---
id: p-wqhrcfrpbq
title: The git WAL test of ten thousand operations takes most of an hour when several fgos-git lib runs share the disk, and workers take it for a hang
status: done
statusC: done
priority: P2
area: git
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-15
createdBy: supervisor:fgos-x2gf@fg-server2
---

# Why

wal::tests::ten_thousand_terminal_operations_have_no_record_directories (packages/git/rust/src/wal.rs) does several fsyncs per operation and prints nothing until it ends. On 2026-12-15 three concurrent runs each progressed at about 195 operations per minute, roughly 50 minutes for one test. A lead asked the supervisor to kill a run that was healthy.

# Done when

The no-record-directories property and the ledger size bound stay proven on Linux, and cargo test -p fgos-git --lib finishes in a few minutes while two other copies run on the same disk.

# Notes

Evidence: plan 261213-0816-narrow-test-evidence, coordination-help event 157d4cb737cbdd84. Runtime of the test alone on an idle disk was not measured. Windows already runs 1000 operations instead of 10000.

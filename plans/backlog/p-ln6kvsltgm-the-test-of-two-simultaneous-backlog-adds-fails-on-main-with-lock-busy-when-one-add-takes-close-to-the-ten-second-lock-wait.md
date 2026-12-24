---
id: p-ln6kvsltgm
title: The test of two simultaneous backlog adds fails on main with lock-busy when one add takes close to the ten-second lock wait
status: proposed
priority: P1
area: work-item
workType: task
discoveredFrom: p-peokivdmox
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-u4ra@fg-server2
---

# Why

apps/fgos/tests/backlog_add.rs, test two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate, expects the second add to be refused near-duplicate. The second add waits at most 10000 ms for the work-item-record lock while the first holds it through its index build and search. On fg-server2 on 2026-12-16 at main 6f2d20d93d it failed 1 of 3 runs alone with lock-busy waited_ms=10000; the passing runs took 7.9 s and 8.5 s. It turned release check c-6588-1797396995396 red, which then stopped before later test binaries. A real user can meet the same refusal when two agents add rows at once on a slow disk.

# Done when

Two simultaneous adds of one idea end with one row and one near-duplicate refusal whatever the disk speed, because the lock is not held for the whole index build or the wait covers it; the existing test passes 20 of 20 runs on a disk-backed temp directory without weakening its assertions.

# Notes

Trunk red, not caused by plan 261210-1810-semantic-search-space: it also failed on origin/main 658440f00c on fg-server with TMPDIR on disk. Related: p-jiyel5iw52 (the release check stops at the first failing binary).
Gate c-24578-1798097094994 (2026-12-24, plan 261224-0717, tip 8e9b13134a) was red on this test and green in the branch-point rerun: lock-busy waited_ms=10000 on work-item-record.

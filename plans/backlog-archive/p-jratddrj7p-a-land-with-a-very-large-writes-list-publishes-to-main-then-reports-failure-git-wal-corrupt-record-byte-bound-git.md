---
id: p-jratddrj7p
title: "A land with a very large writes list publishes to main, then reports failure git-wal-corrupt: record byte bound (git)"
status: done
statusC: done
priority: P1
area: git
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: supervisor:fgos-24hg@fg-server2
---

# Why

On 2026-12-15 the land of narrow-test-evidence/p08 (ticket c-88204-1797318242621) passed its whole gate and published d703a99ece to main and origin, then exited 1 with code publish and message 'git-wal-corrupt: record byte bound'. The friction record names step prepare. A lead or supervisor reading that answer believes the work is not on main and may land it again, after 13 minutes of gate. The WAL refuses a record above MAX_RECORD, 64 KiB (packages/git/rust/src/wal.rs:12 and 2378). The begin step checks the size before anything runs, but this later record was checked only after the publish. The land passed a very long --writes list; that this list is what filled the record is inferred, not proven.

# Done when

A land whose record would exceed the bound is refused before it publishes, or the record no longer grows with the writes list, and a land that did publish never answers as failed. A test covers a land with a writes list large enough to hit the bound today.

# Notes

fgos git recover right after answered nothing interrupted, and later lands (5ac4e6cedb, 1d1a46344a) worked, so the journal itself is not damaged. An earlier git-wal-corrupt from land/gate-door-two-levels at 2026-12-15T03:41Z may share the cause; not checked.
Seen again 2026-12-24 on plan 261222-1321 (coordination-help 38f63e8a9e8591d9): a sync changing about 450 or more files fails with the same record byte bound and leaves the merge open with a pending Sync. The fix and its test should cover sync as well as land.

---
id: ds-accws2xv53
title: "Discovery: A land with a very large writes list publishes to main, then reports failure git-wal-corrupt: record byte bound (git)"
status: settled
source:
  - p-jratddrj7p
created: 2026-12-24
case: wf-run-1798073900403-b00719c9
---

# Discovery: A land with a very large writes list publishes to main, then reports failure git-wal-corrupt: record byte bound (git)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both failures are WAL records that grow with the changed-path set and are only bound-checked when installed (64 KiB). Land: LandVerified carries a serialized CheckoutProof (paths plus old and next fingerprints) and is appended after the push to origin and before the local ref update, so origin holds the commit while the land answers a publish failure. Sync: SyncState carries the conflicts, staged and clean_modes lists and is appended after the merge ran, which leaves the merge open. The item's inference that the --writes list filled the record is inaccurate: the proof is built from the target-to-candidate diff.

## 4. Quyết định đã chốt

**D1**

> Scope covers both land and sync, as the item's 2026-12-24 note says.

**D2**

> The item allows either outcome: refuse before anything is published or merged, or keep records from growing with the path count. In either case a land that did publish must not answer as failed. The planner picks the mechanism.

**D3**

> A fix that digests the lists must keep land and sync recovery working (both read the recorded lists) and must still read chains already written in the listed form, as PathSet does for scoped commits.

**D4**

> Tests size the case by the number of changed paths (a few hundred or more), not by the length of the --writes argument.

## Hand-off

**Outcome (the item as written)**

> A land with a very large writes list publishes to main, then reports failure git-wal-corrupt: record byte bound (git)
> 
> 
> # Why
> 
> On 2026-12-15 the land of narrow-test-evidence/p08 (ticket c-88204-1797318242621) passed its whole gate and published d703a99ece to main and origin, then exited 1 with code publish and message 'git-wal-corrupt: record byte bound'. The friction record names step prepare. A lead or supervisor reading that answer believes the work is not on main and may land it again, after 13 minutes of gate. The WAL refuses a record above MAX_RECORD, 64 KiB (packages/git/rust/src/wal.rs:12 and 2378). The begin step checks the size before anything runs, but this later record was checked only after the publish. The land passed a very long --writes list; that this list is what filled the record is inferred, not proven.
> 
> # Done when
> 
> A land whose record would exceed the bound is refused before it publishes, or the record no longer grows with the writes list, and a land that did publish never answers as failed. A test covers a land with a writes list large enough to hit the bound today.
> 
> # Notes
> 
> fgos git recover right after answered nothing interrupted, and later lands (5ac4e6cedb, 1d1a46344a) worked, so the journal itself is not damaged. An earlier git-wal-corrupt from land/gate-door-two-levels at 2026-12-15T03:41Z may share the cause; not checked.
> Seen again 2026-12-24 on plan 261222-1321 (coordination-help 38f63e8a9e8591d9): a sync changing about 450 or more files fails with the same record byte bound and leaves the merge open with a pending Sync. The fix and its test should cover sync as well as land.

**Verify command**

> cargo test -p fgos-git -p fgos-land

**Evidence**

> packages/git/rust/src/wal.rs:12 - MAX_RECORD is 64 KiB
> packages/git/rust/src/wal.rs:2467 - install_ordered refuses a larger record with 'record byte bound'
> packages/git/rust/src/wal.rs:2297 - begin pre-checks only the intent record (record zero)
> packages/land/rust/src/land.rs:1856 - the candidate is pushed to the remote before publish_land is called
> packages/git/rust/src/land.rs:1295 - LandVerified with the checkout proof is appended before the update-ref at line 1318
> packages/git/rust/src/land.rs:2366 - CheckoutProof holds paths, old and next, one entry per changed path
> packages/git/rust/src/land.rs:2455 - the proof's paths come from git diff target..candidate, not from the writes list
> packages/land/rust/src/land.rs:1900 - any publish_land error becomes a refusal at step publish, even though the push already delivered
> packages/git/rust/src/land.rs:2818 - recover_land requires and reads the recorded proof
> packages/git/rust/src/sync.rs:351 - SyncState records conflicts, staged and clean_modes after the merge at line 289
> packages/git/rust/src/sync.rs:993 - finishing a sync reads the recorded staged list
> packages/git/rust/src/wal.rs:658 - PathSet already records a count and digest to keep a record bounded, and still reads listed records

Source: p-jratddrj7p

discussion: settled

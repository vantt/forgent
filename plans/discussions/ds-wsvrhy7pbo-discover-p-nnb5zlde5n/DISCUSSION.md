---
id: ds-wsvrhy7pbo
title: "Discovery: Test two_concurrent_lands_into_one_target_serialize is flaky under load"
status: settled
source:
  - p-nnb5zlde5n
created: 2026-12-24
case: wf-run-1798092352466-0b506334
---

# Discovery: Test two_concurrent_lands_into_one_target_serialize is flaky under load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A branch land syncs (fetch, then catch-up) before it takes the merge slot, so a concurrent land's live fetch chain answers the retryable resource-busy. The test accepts only land-slot-already-held, which means the caller itself already holds the merge slot; prepare_land is called with no held locks, so this test cannot get it. A busy slot answers merge-slot-busy.

## 4. Quyết định đã chốt

**D1**

> Take the first Done-when option: change the test so a losing land may refuse only with resource-busy or merge-slot-busy, each with retryable true, and keep the assertion that at least one land succeeds.

**D2**

> Do not map fetch contention to land-slot-already-held: that code names a different fault (the caller already holds the slot).

**D3**

> Do not accept resource-recovery-required in the test: a live writer must not be reported as needing recovery.

## Hand-off

**Outcome (the item as written)**

> Test two_concurrent_lands_into_one_target_serialize is flaky under load
> 
> 
> # Why
> 
> Under a loaded machine the second land returned resource-busy (RemoteFetch held by a live writer) instead of land-slot-already-held and failed the land gate once; the rerun passed.
> 
> # Done when
> 
> The test accepts only the documented refusal, or the land maps the fetch contention to land-slot-already-held; ten reruns under load stay green.
> 
> # Notes
> 
> found during the rc.21 release, 2026-12-11

**Verify command**

> for i in 1 2 3 4 5 6 7 8 9 10; do cargo test -p fgos-land --test land two_concurrent_lands_into_one_target_serialize -- --exact || exit 1; done

**Evidence**

> packages/land/rust/tests/land.rs:1539-1555 - two lands run in parallel with a 30000 ms wait; every refusal must be land-slot-already-held
> packages/land/rust/src/land.rs:1740-1744 - branch_attempt syncs the target before any merge slot is held
> packages/land/rust/src/land.rs:1056-1066 - that sync calls fetch_refs and passes its refusal through
> packages/git/rust/src/refs.rs:362-369 - an unfinished chain with a live writer on the same resource answers busy resource-busy
> packages/git/rust/src/land.rs:644-646 - land-slot-already-held is returned only when the caller's held locks include merge-slot
> packages/git/rust/src/land.rs:694-700 - a merge slot still held after wait_ms answers merge-slot-busy
> docs/platform/git/spec.md:123 - resource-busy is documented as retryable for an active chain whose writer is alive

Source: p-nnb5zlde5n

discussion: settled

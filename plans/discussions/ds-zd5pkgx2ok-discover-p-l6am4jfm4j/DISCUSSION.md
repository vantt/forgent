---
id: ds-zd5pkgx2ok
title: "Discovery: Lock-acquire timing tests flake under full cargo workspace load"
status: settled
source:
  - p-l6am4jfm4j
created: 2026-12-24
case: wf-run-1798094542968-158dfef8
---

# Discovery: Lock-acquire timing tests flake under full cargo workspace load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both named tests reacquire a lock immediately after releasing it. Commit 3a51b745b0, made hours after the 2026-10-22 sighting, fixed a release probe whose shared lock a forked child could keep until exec, which made an immediate exclusive try fail. This link is inferred, not reproduced. Remaining work is to run both test binaries repeatedly and close if green.

## 4. Quyết định đã chốt

**D1**

> Do not lengthen lock waits now: the distribution test makes a single try, and the likely cause is already fixed on main.

**D2**

> Close on repeated green runs of both test binaries; if either fails, capture the error text and reopen the cause.

## Hand-off

**Outcome (the item as written)**

> Lock-acquire timing tests flake under full cargo workspace load
> 
> 
> # Why
> 
> Seen 2026-10-22 by lane MAIL on branch mailbox/v1-v3 (which does not touch these crates): fgos-git killed_move_repairs_only_the_recorded_destination_and_preserves_bytes and fgos-distribution test_lock_exclusive_and_release each failed once with a lock-acquire timeout under full-workspace parallel load; both pass alone. Likely a fixed wait too short under contention.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-62b
> old status: todo
> kind: bug
> deps: none
> refs: none

**Verify command**

> for i in $(seq 1 30); do cargo test -p fgos-distribution --lib && cargo test -p fgos-git --test worktree || exit 1; done

**Evidence**

> packages/holder-lock/rust/src/driver/flock.rs:621 - the release probe is unlocked before close, the fix from 3a51b745b0 (2026-10-22 17:53)
> plans/261017-1313-fgos-platform-program-board/log.md:2110 - the flake was recorded on 2026-10-22 from mailbox/v1-v3, whose tip 430dd1bf0c is from 11:03
> packages/distribution/rust/src/store.rs:388 - the test drops the lock and retakes it at once
> packages/distribution/rust/src/store.rs:51 - install.lock uses Wait::Try, so it cannot time out
> packages/git/rust/tests/worktree.rs:364 - repair is called a second time immediately after the first
> packages/git/rust/src/recovery.rs:29 - the recovery lock is taken with Wait::Ms(0)

Source: p-l6am4jfm4j

discussion: settled

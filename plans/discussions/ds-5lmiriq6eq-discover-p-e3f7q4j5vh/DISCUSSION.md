---
id: ds-5lmiriq6eq
title: "Discovery: test/util/session-identity.test.mjs's \"3-hop walk reaches the real ancestor across a spawned…"
status: settled
source:
  - p-e3f7q4j5vh
created: 2026-12-24
case: wf-run-1798094529501-937ae6ab
---

# Discovery: test/util/session-identity.test.mjs's "3-hop walk reaches the real ancestor across a spawned…

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Nothing is left to fix. test/util/session-identity.test.mjs and src/identity/session-identity.mjs (moved there from src/util/) were deleted by f751cc10c4, and writer identity now lives in packages/identity/rust, where the 3-hop pid walk was replaced by a terminal-head rule. The flake had also been fixed earlier under tsk-5n6 with an explicit 2000 ms execFile timeout. This answers the triage question that the row's done-when points to.

## 4. Quyết định đã chốt

**D1**

> No test or production change: do not widen timing or recreate the deleted Node test.

**D2**

> The row is obsolete and should be disposed of by whoever owns backlog status, not implemented. It closes done only through a done plan citing it, so the dispatcher chooses the closing route.

## Hand-off

**Outcome (the item as written)**

> test/util/session-identity.test.mjs's "3-hop walk reaches the real ancestor across a spawned…
> 
> 
> # Why
> 
> test/util/session-identity.test.mjs's "3-hop walk reaches the real ancestor across a spawned process chain" test uses real wall-clock/process-scheduling timing (spawns a real 3-hop child-process chain and asserts the pid-walk resolves the exact real ancestor pid), making it prone to spurious failure under heavy system load -- the same class of flake already tracked for test/runner/dispatch.test.mjs (tsk-2y1) and test/state/porting-store.test.mjs (tsk-597), but this is a third, distinct file/test not covered by either. Confirmed live today (tsk-1wdf's own return/approve/catchup cycle, 2026-08-20): this exact test failed twice during concurrent full-suite npm test runs launched back-to-back under heavy load (once expecting pid 2918942/source 'pid', got 2919607/source 'unresolved'; once expecting 3075730/source 'pid', got 3076554/source 'unresolved') -- both times it passed cleanly (24/24 tests, including this one, ~400-1400ms) when the same file was rerun in isolation via node --test test/util/session-identity.test.mjs right after. Confirmed real-machine timing flake, not a regression: nothing in either failing session's diff touched src/util/session-identity.mjs or the pid-walk machinery. Cost: same as tsk-2y1 -- an unrelated single-test failure in a 3700+-test verify can park a real, unrelated item at fgos approve/return with a verify-fail reason, forcing a manual diagnose-isolate-rerun-recover cycle (catchup) that itself burns another multi-minute full-suite run. Fix direction, same shape as tsk-2y1: widen the timing margin for the 3-hop walk assertion and/or mock/stub process scheduling instead of asserting against a real spawned process chain's real pid values, so the assertion no longer depends on real OS scheduling jitter under load.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-5n6
> old status: blocked
> kind: bug
> deps: tsk-2y1
> refs: none

**Verify command**

> test ! -e test/util/session-identity.test.mjs && test ! -e src/identity/session-identity.mjs

**Evidence**

> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:321 - tsk-5n6 is to be decided by whether the Node session-identity test still exists after identity moved to Rust
> f751cc10c4 - git log --diff-filter=DR shows test/util/session-identity.test.mjs and src/identity/session-identity.mjs deleted; git ls-files at main HEAD 7e58cd7de5 lists neither
> docs/explanation/session-identity-3hop-walk-flaky-test.md:32 - the fix that shipped under tsk-5n6 injected a 2000 ms execFile timeout into the test
> docs/platform/identity/spec.md:282 - writer identity moved to the Rust crate and the 3-hop pid walk became 'highest ancestor with a terminal, else session id'
> packages/identity/rust/src/resolve.rs:144 - terminal_head takes a ProcessTree port in place of the old walk
> packages/identity/rust/tests/directory.rs:673 - terminal-head liveness is tested against a fake process table

Source: p-e3f7q4j5vh

discussion: settled

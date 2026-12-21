---
id: p-e3f7q4j5vh
title: test/util/session-identity.test.mjs's "3-hop walk reaches the real ancestor across a spawned…
status: proposed
priority: P3
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

test/util/session-identity.test.mjs's "3-hop walk reaches the real ancestor across a spawned process chain" test uses real wall-clock/process-scheduling timing (spawns a real 3-hop child-process chain and asserts the pid-walk resolves the exact real ancestor pid), making it prone to spurious failure under heavy system load -- the same class of flake already tracked for test/runner/dispatch.test.mjs (tsk-2y1) and test/state/porting-store.test.mjs (tsk-597), but this is a third, distinct file/test not covered by either. Confirmed live today (tsk-1wdf's own return/approve/catchup cycle, 2026-08-20): this exact test failed twice during concurrent full-suite npm test runs launched back-to-back under heavy load (once expecting pid 2918942/source 'pid', got 2919607/source 'unresolved'; once expecting 3075730/source 'pid', got 3076554/source 'unresolved') -- both times it passed cleanly (24/24 tests, including this one, ~400-1400ms) when the same file was rerun in isolation via node --test test/util/session-identity.test.mjs right after. Confirmed real-machine timing flake, not a regression: nothing in either failing session's diff touched src/util/session-identity.mjs or the pid-walk machinery. Cost: same as tsk-2y1 -- an unrelated single-test failure in a 3700+-test verify can park a real, unrelated item at fgos approve/return with a verify-fail reason, forcing a manual diagnose-isolate-rerun-recover cycle (catchup) that itself burns another multi-minute full-suite run. Fix direction, same shape as tsk-2y1: widen the timing margin for the 3-hop walk assertion and/or mock/stub process scheduling instead of asserting against a real spawned process chain's real pid values, so the assertion no longer depends on real OS scheduling jitter under load.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5n6
old status: blocked
kind: bug
deps: tsk-2y1
refs: none

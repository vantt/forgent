---
id: p-33j2ljpkq2
title: "test/runner/dispatch.test.mjs's \"spawnWorker: idleTimeoutMs resets on every chunk -- a worker…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

test/runner/dispatch.test.mjs's "spawnWorker: idleTimeoutMs resets on every chunk -- a worker producing periodic output past the idle budget still completes normally" test uses real wall-clock timing against a real spawned subprocess (a 400ms idleTimeoutMs budget vs. a 150ms real tick interval, per the test's own comment: idleTimeoutMs is smaller than the total runtime but larger than the gap between any two ticks -- only passes if the idle timer truly resets per chunk) instead of mocked/fake timers, making it prone to spurious failure under system load since the margin depends on real OS process scheduling, not a deterministic clock. Confirmed live (tsk-vuj, 2026-08-20): this exact test failed inside a concurrent full-suite npm test run (fgos return's own re-verify, DispatchError worker-timeout, killed after 400ms with no output) but passed cleanly when re-run in isolation via node --test --test-name-pattern, completing in 1038ms with comfortable margin -- directly caused an extra ~5-6 minute fgos return diagnose-and-retry cycle (move blocked -> doing, return again) that would recur for any future item whenever system load coincides with this test running. Fix: widen the timing margin (e.g. a larger idleTimeoutMs relative to a slower tick interval) and/or switch to mocked/fake timers so the assertion no longer depends on real scheduling jitter.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2y1
old status: blocked
kind: bug
deps: none
refs: none

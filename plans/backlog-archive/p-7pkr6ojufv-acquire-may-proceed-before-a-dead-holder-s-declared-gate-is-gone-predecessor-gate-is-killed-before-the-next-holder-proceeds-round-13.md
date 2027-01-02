---
id: p-7pkr6ojufv
title: "Acquire may proceed before a dead holder's declared gate is gone: predecessor_gate_is_killed_before_the_next_holder_proceeds round 13"
status: done
priority: P1
area: holder-lock
created: 2026-12-08
createdBy: lead:fgos-xrtj@fg-server2
---

# Why

Release check c-9788-1796666887530 (2026-12-07, fg-server2, branch confinement-to-rust/p05, which does not touch packages/holder-lock) failed cargo test packages/holder-lock/rust/tests/multiprocess.rs:166 with 'round 13: acquired while the gate 2392782 was still alive'. The same test passed in c-1180-1796663930085 and earlier gates. The invariant is that the next acquirer kills the dead holder's declared gate before it proceeds; a failure means either a real kill-then-proceed race in acquire or the liveness observer reading a process being torn down as alive. Unlike p-k4tf5aerpc (a /proc scan blocked by unreadable foreign processes in fgctl-upgrade.test.mjs), this is the Rust crate's own predecessor-check ordering.

# Done when

The cause is proven (acquire returns before the gate is gone, or observe misreads a dying process) and fixed at that cause; the test passes repeatedly while the full gate runs in parallel on the same machine.

# Notes

Evidence log: .fgos/runtime/head-tickets/lead-forgent-261124-1853-confinemen/c-9788-1796666887530.log around line 21352. Related to p-llul5d2tzw (tests that fail only under full-suite load).

## Progress

Plan 261208-1813-release-land-no-false-fail, phase 1 (reports/holder-lock-round-13.md, commit 15032c5f6e on branch release-land-no-false-fail): the full-gate-green-under-load phase 2 report proved no cause. 20 of 20 passes under load, but a warm-up run failed with the original symptom (round 3, gate pid already gone: Absent), so it is about 20 of 21. Row stays open; the cause needs a coordination-help to the owner of the holder-lock fix.

2026-12-09 (verified after merging origin/main): fixed by commits `71bb95bc75` and `671344a489` (`packages/process/rust/src/platform/linux.rs` `classify_stat_error` classifies ESRCH on a reaped pid as `Observed::Absent`). Verified 21 of 21 passing runs (warm-up + 20 consecutive runs) of `cargo test -p fgos-holder-lock --test multiprocess` under parallel host load in `plans/261208-1813-release-land-no-false-fail/reports/holder-lock-round-13.md`.

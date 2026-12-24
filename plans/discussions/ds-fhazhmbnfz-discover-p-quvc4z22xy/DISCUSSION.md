---
id: ds-fhazhmbnfz
title: "Discovery: supervise_terminal_fake_herdr test can hang under load"
status: settled
source:
  - p-quvc4z22xy
created: 2026-12-24
case: wf-run-1798092727158-41c171c6
---

# Discovery: supervise_terminal_fake_herdr test can hang under load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item means the 13 tests of the supervise_terminal_fake_herdr module, now part of the fgos-run-supervisor `all` test binary. Three observations exist: a CI step that sat in it until the 30 minute job cap (2026-12-08, cause never proven); a deadline-stop wait timeout (2026-12-15, a race that a 2026-12-16 commit names and fixes); and two wait timeouts under load average 25 to 47 (2026-12-23, load inferred, not proven). The 12-23 ones are failures within a bound, not hangs. The done criteria cover both routes (finish within bound, or name the cause and keep one owning proof), so no owner decision is needed to plan.

## 4. Quyết định đã chốt

**D1**

> Scope is the whole module, including the deadline-stop case of p-xhvdv3zrcj, which was merged into this row.

**D2**

> p-72ekvim57g and p-gbzj352wiu also cover load timeouts of these tests; the planner should plan them together or link them, not fix the same tests twice.

**D3**

> Do not treat the 2026-12-08 hang as reproduced. That it was only the 30 minute cap is an inference: the cargo test step passed in 37 minutes on 2026-12-11 under a 60 minute cap.

**D4**

> Unbounded waits worth checking first for a true hang: wait_with_output in the finish helper and the adopt command's .output() call.

**D5**

> Do not assert less about supervisor behaviour to get a pass. The verify command is a single unloaded run; proof under load needs repeated runs on a loaded machine.

## Hand-off

**Outcome (the item as written)**

> supervise_terminal_fake_herdr test can hang under load
> 
> 
> # Why
> 
> The fg-server stabilize-batch-3 notes record a hang of this test that was never given a backlog row.
> 
> # Done when
> 
> The test finishes within its own bound under the gate load, or its cause is named and the test is replaced by the one owning proof.
> 
> # Notes
> 
> Source: plans/reports of the stabilize-batch-3 land; branch fg-server/stabilize-batch-3.

**Verify command**

> cargo test --locked -p fgos-run-supervisor supervise_terminal_fake_herdr

**Evidence**

> packages/run-supervisor/rust/tests/all.rs:64 - the module is included in the aggregate `all` test binary
> packages/run-supervisor/rust/tests/supervise_terminal_fake_herdr.rs:16 - LIMIT is 90 s and STEP (line 17) is 40 s
> packages/run-supervisor/rust/tests/supervise_terminal_fake_herdr.rs:113 - brief_taken waits STEP for the agent binding and for two things typed at the pane
> packages/run-supervisor/rust/tests/supervise_terminal_fake_herdr.rs:763 - the adopt command uses .output() with no time bound
> packages/run-supervisor/rust/tests/support/supervisor.rs:314 - finish calls wait_with_output after its bounded exit loop, so reading stdout has no time bound
> plans/reports/fg-server-261208-1506-stabilize-batch-3-handoff.md:55 - the CI cargo test step sat in this binary until the job timeout; it passed locally 13 of 13 in 16 s; no cause proven
> plans/reports/general-purpose-261211-1057-ci-main-3e6e9ca6ae-diagnosis.md:10 - the cargo test step later passed in 37 min 12 s under the 60 minute cap
> plans/backlog-archive/p-xhvdv3zrcj-ci-red-once-the-run-supervisor-test-a-deadline-stop-names-a-provider-stop-on-the-screen-times-out-waiting-for-the-pane-input-on-ubuntu.md:6 - mergedInto p-quvc4z22xy; commit 3cf60fc199 (2026-12-16) later removed the race between the deadline-stop screen and the soft deadline
> plans/backlog/p-gbzj352wiu-16-run-supervisor-tests-ran-out-of-their-wait-in-one-release-check-on-a-busy-machine-so-the-release-was-refused.md:14 - two fake_herdr tests ran out of their wait in a release check on a busy machine
> plans/backlog/p-72ekvim57g-tests-that-fail-only-under-load-two-adds-of-one-idea-and-the-fake-herdr-terminal-tests.md:14 - a second row for the same fake_herdr timeouts under load

Source: p-quvc4z22xy

discussion: settled

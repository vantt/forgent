---
id: ds-lsvrhc5qa7
title: "Discovery: The closing-block test 'a doctor that still names a fix runs doctor --fix' fails intermittently: the second `fgctl init` exits 2 instead of 0"
status: settled
source:
  - p-5ltd7wkj7v
created: 2026-12-24
case: wf-run-1798082450775-9a740e87
---

# Discovery: The closing-block test 'a doctor that still names a fix runs doctor --fix' fails intermittently: the second `fgctl init` exits 2 instead of 0

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No open product or scope question. The likely path is a release-scope doctor row still failing on the second doctor of the second `fgctl init`; which row is unknown. Leading unproven hypothesis: a 3 s probe timeout (shell pin or hook shim) under load. First print `again.stdout` in the assertion message, loop the test under load to name the row, then fix in production code or the fixture.

## 4. Quyết định đã chốt

**D1**

> Adding stdout to the assertion message is diagnostic only and does not weaken the owning proof

**D2**

> No env switch or skip; the 20-run requirement and the existing assertions stay as the item states

## Hand-off

**Outcome (the item as written)**

> The closing-block test 'a doctor that still names a fix runs doctor --fix' fails intermittently: the second `fgctl init` exits 2 instead of 0
> 
> 
> # Why
> 
> On 2026-12-11 test/rust-host/closing-block.test.mjs test 3 failed in the full npm run and in the first isolated run at main 92a29c4423 (assertion at closing-block.test.mjs:197, `again.status` 2, stderr 'not ready: the checks listed above need you'), then passed in three later runs, and passes at the suite baseline 1f90a0b66. A git bisect named 12e7fc097b, but that commit passed on rerun, so the bisect result is a false positive. The same file's CPU rose from 102 s to 488 s between the baseline and the full run. The cause is unknown.
> 
> # Done when
> 
> The cause of the intermittent exit 2 is found and fixed in production code or the fixture (never an env switch or a skip); the test then passes in 20 consecutive isolated runs, and the test's owning proof is unchanged in strength.
> 
> # Notes
> 
> First step: run the single test in a loop (node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs) and keep the stdout of the failing second init, which the test prints only as the assertion message; look for a release-scope doctor row that depends on machine state (time, free disk, a shell pin or the PATH built by withHostPackagingRows). Triage report: plans/reports/triage-261212-0244-npm-red-triage.md.

**Verify command**

> for i in $(seq 1 20); do node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs || exit 1; done

**Evidence**

> packages/distribution/rust/src/init.rs:853-880 - a doctor that is not clean runs `doctor --fix` then a second `doctor --json`; a failing release-scope row there returns NotReady (exit 2)
> test/rust-host/closing-block.test.mjs:132 - test 3's second init asserts exit 0 with only stderr as the message; the failing row ids are printed on stdout (init.rs:876), so the recorded failure does not name the row
> packages/distribution/rust/src/agent_hooks.rs:1945 - the shell-pin probe (`bash --version`) has a 3 s timeout (hypothesis: fails under load)
> packages/distribution/rust/src/agent_hooks.rs:2356 - the hook shim probe has a 3 s timeout (hypothesis: fails under load)
> plans/261127-0829-red-tests-before-release/reports/phase-05/result.md:19 - an earlier run records a whole-file timeout of this test file under load average 12.9 (a different symptom, shows load sensitivity only)

Source: p-5ltd7wkj7v

discussion: settled

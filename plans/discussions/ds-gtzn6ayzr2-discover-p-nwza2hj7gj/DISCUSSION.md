---
id: ds-gtzn6ayzr2
title: "Discovery: Run-supervisor and runner execution: write Rust tests for the resume refusals, supersede paths and SIGKILL cases, then retire nine Node files"
status: settled
source:
  - p-nwza2hj7gj
created: 2026-12-24
case: wf-run-1798155383441-29098d47
---

# Discovery: Run-supervisor and runner execution: write Rust tests for the resume refusals, supersede paths and SIGKILL cases, then retire nine Node files

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Plannable. Write Rust tests for the --resume refusals (resume-in-progress, attempt-still-running), the supersede paths, the controller SIGKILL cases and the terminal-fallback pane handling, then retire the Node files whose unowned assertions they take over. The refusals still have no Rust test. The item says nine files, but the report never names the three runner ones and only seven are in scope: the six host-driving run-supervisor files and run-brief-not-delivered. This file list is an inference from the report, the sibling row and the parent discussion, so the planner should state it in the plan.

## 4. Quyết định đã chốt

**D1**

> Retire set: test/run-supervisor/{resume-adopts, crash-matrix-adopt-resume, direct-crash-matrix, terminal-crash-matrix, terminal-cutover, terminal-fallback}.test.mjs and test/runner/execution/run-brief-not-delivered.test.mjs.

**D2**

> test/runner/execution/committed-config-login-stores.test.mjs is not planned again: commit bc6ed463fa already retired it under sibling p-e3tmgbbeuw.

**D3**

> test/runner/worktree-ports.test.mjs stays: it is addon-backed, which parent discussion ds-gt7ue4v5wi D3 puts out of scope.

**D4**

> The three run-supervisor contracts*.test.mjs files and unit-run-result-fixtures.test.mjs stay: they do not drive Rust.

**D5**

> A file is retired only when every assertion listed as not owned has a named Rust owner; medium and low confidence rows are re-read first (ds-gt7ue4v5wi D4).

## Hand-off

**Outcome (the item as written)**

> Run-supervisor and runner execution: write Rust tests for the resume refusals, supersede paths and SIGKILL cases, then retire nine Node files
> 
> 
> # Why
> 
> The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 4) found six run-supervisor and three runner Node files whose unowned behaviour has no Rust test: the --resume refusals resume-in-progress and attempt-still-running in packages/execution/engine/src/unit_run/start.rs appear in no Rust test at all (checked again with git grep on 2026-12-18), plus supersede paths, controller SIGKILL cases and terminal-fallback pane handling.
> 
> # Done when
> 
> Each listed behaviour has a Rust test next to its code, each Node file's unowned assertion names its new owner, then the nine files are retired.
> 
> # Notes
> 
> Depends on the measurement report. Part of p-tjt3be7edz.

**Verify command**

> fgos coding test run --base main

**Evidence**

> packages/execution/engine/src/unit_run/start.rs:810 - resume path refuses resume-in-progress; line 734 refuses it on the fresh-start path
> packages/execution/engine/src/unit_run/start.rs:901 - attempt-still-running refusal; git grep of apps, engine tests and run-supervisor tests finds neither code
> packages/execution/engine/tests/unit_run.rs:1875 - the engine test host already implements adopt_state, a place to drive the refusal
> test/run-supervisor/resume-adopts.test.mjs:79 - Node proof of the still-running refusal; line 151 of the two-resume case; lines 95, 185 and 217 of supersede paths
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:91 - plan 4 counts 6 run-supervisor and 3 runner files without naming them
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:96 - addon-backed files are not part of the move; line 207 marks worktree-ports as addon-backed, low confidence
> plans/backlog-archive/p-e3tmgbbeuw-config-standard-content-checks-judge-six-node-tests-that-read-core-config-standard-through-the-host-and-give-each-a-content-test-beside-golden-standard-rs.md:16 - the sibling, now done, owned committed-config-login-stores
> plans/discussions/ds-gt7ue4v5wi-discover-p-tjt3be7edz/DISCUSSION.md:37 - addon-backed tests are out of scope

Source: p-nwza2hj7gj

discussion: settled

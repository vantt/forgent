---
id: ds-si2ss4rkr2
title: "Discovery: Release node check fails: a test leaves agy --bg-updater processes running in its temp dir"
status: settled
source:
  - p-odfmpw6tme
created: 2026-12-24
case: wf-run-1798113429114-b5cb64df
---

# Discovery: Release node check fails: a test leaves agy --bg-updater processes running in its temp dir

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The leak path is in the doctor tests: full `fgos doctor` runs `agy models` (row models-served-by-cli), and the setup tests spawn it under a fresh temp HOME with the real agy on PATH. Fix in the shared setup harness by putting a stub agy on PATH with the existing seedStubAgentClis, before NO_CLAUDE_ENV copies process.env. Traced from code and release logs, not reproduced by a run.

## 4. Quyết định đã chốt

**D1**

> Keep the real agy out of the tests with a stub on PATH (existing test/helpers/agent-clis.mjs) in the shared setup-checks harness; no production code change and no check-skipping switch.

**D2**

> The runner's existing leftover-process check is the owning proof; no new test is needed.

## Hand-off

**Outcome (the item as written)**

> Release node check fails: a test leaves agy --bg-updater processes running in its temp dir
> 
> 
> # Why
> 
> Release ticket c-608311-1797649426101 (2026-12-19) ended checks-failed although the node suite passed 885/885: run-tests found two `agy --bg-updater --app_data_dir=antigravity-cli` processes left in its temp dir and killed them. The antigravity CLI forks a self-updater that outlives the test, so every release stays red until this is fixed.
> 
> # Done when
> 
> The node suite run by `fgos coding test run --only node` leaves no agy updater process behind (the test that starts agy disables its updater or stops and waits for it), and a release run passes its node check.
> 
> # Notes
> 
> Log: .fgos/runtime/head-tickets/supervisor-forgent/c-608311-1797649426101.log (tail). Find the test that spawns agy with a temp HOME/app dir; likely an agent-CLI probe or setup test.
> 
> 2026-12-24, reported by the lead of plan 261224-0717 from gate c-17247-1798086066081: seen again, the node check exited 1 with 834 passed and 0 failed because four agy --bg-updater processes were left in the suite temp dir. It was also red at the branch point.

**Verify command**

> fgos coding test run --only node

**Evidence**

> apps/fgos/src/wiring/doctor/execution.rs:140 - doctor row models-served-by-cli runs the executor CLI's model list through run_bounded, with doctor's env
> packages/execution/rust/src/runner_check.rs:1042 - model_list_args: only agy has one, `agy models`
> core/config-standard/runner.yaml:213 - the shipped standard declares gemini, whose invocations run `command: agy`
> test/setup/helpers/setup-checks-harness.mjs:57 - runHostDoctor spawns the real host; the harness neutralizes claude (NO_CLAUDE_ENV) but not agy
> test/setup/checks-doctor-config.test.mjs:27 - full doctor runs under a fresh temp HOME with the inherited PATH (also dir-resolution, agy-permissions, yaml-parse-failures)
> test/setup/agent-wiring.test.mjs:63 - this test already puts a do-nothing agy first on PATH
> test/helpers/agent-clis.mjs:22 - seedStubAgentClis, an existing helper that puts stub CLIs on PATH
> .fgos/runtime/head-tickets/supervisor-forgent/c-608311-1797649426101.log:5691 - after 885 passes, two `agy --bg-updater --gemini_dir=.gemini` processes were left in the suite temp dir

Source: p-odfmpw6tme

discussion: settled

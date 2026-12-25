---
id: ds-gt7ue4v5wi
title: "Discovery: Move the black-box CLI tests from the Node harness to Rust"
status: settled
source:
  - p-tjt3be7edz
created: 2026-12-24
case: wf-run-1798154862070-719128be
---

# Discovery: Move the black-box CLI tests from the Node harness to Rust

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> What moves is settled. It is the black-box tests that drive the staged fgos host or fgctl, not every Node file: on 2026-12-18, 61 of 181 files drove the host, 9 drove fgctl and 35 the native addon (outside this row, which names fgos and fgctl); 176 test files exist now. Most are PARTIAL, so Rust tests must be written before the Node files are retired. Child rows p-dfcsbdznw5 (host CLI wiring), p-d7t4mcs37i (fgctl flows) and p-nwza2hj7gj (run-supervisor and runner) carry most of it, so p-tjt3be7edz is their umbrella. The row stays proposed until the owner orders it (RUL104).

## 4. Quyết định đã chốt

**D1**

> p-tjt3be7edz is planned as the umbrella over p-dfcsbdznw5, p-d7t4mcs37i and p-nwza2hj7gj; do not plan their files a second time.

**D2**

> No child row's file groups cover test/event-store/triggers.test.mjs, test/event-store/verbs.test.mjs or test/git/e2e-consumer-noncoding.test.mjs; they are the parent's remainder, to be re-read before planning.

**D3**

> Out of scope: addon-backed tests, tests of the repo's own Node scripts (including files that start the host only as a fixture), and the e2e hook tests while .githooks/pre-commit is Node.

**D4**

> A Node file is retired only when every assertion the measurement lists as not owned has a named Rust test; medium and low confidence rows are re-read first.

**D5**

> assert_cmd is an example in the row, not a requirement: no crate uses it, and existing binary tests use CARGO_BIN_EXE_fgos.

**D6**

> release.checks already runs the node suite through 'fgos coding test run', so no change to the recipe is identified; the release-assets-check workflow names Node files and must be updated when they are retired.

## Hand-off

**Outcome (the item as written)**

> Move the black-box CLI tests from the Node harness to Rust
> 
> 
> # Why
> 
> The shipped product has no Node code: a release is the Rust bin/fgos and bin/fgctl. Yet about 180 Node test files under test/ (largest groups rust-host, cli, setup, runner) only spawn the Rust binaries and check their output, so Node stays a test-time dependency and its harness (scripts/run-tests.mjs, per-file 600s watchdog, process-tmp-root) carries its own flake class. In the 2026-12-17 release check on main 0725168437, 16 node files failed, mostly 600s timeouts of these spawn tests under machine load near 150; none pointed at product code.
> 
> # Done when
> 
> Each black-box test that drives fgos or fgctl lives in the owning Rust crate's tests (for example with assert_cmd), its Node twin is retired in the same change with the new owning test named, and release.checks no longer needs the node suite for those behaviours. Tests of the repo's own Node scripts stay where they are.
> 
> # Notes
> 
> Feature idea under RUL104 (better, not bigger: a new feature is built only after the owner chooses it). The owner asked on 2026-12-17 to record it as a backlog row; it stays proposed until the owner orders it.

**Verify command**

> fgos coding test run --base main

**Evidence**

> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:9 - 181 files, 105 drive Rust: 61 staged host, 35 addon, 9 fgctl
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:10 - 1 full duplicate, 71 partial, 12 need a new Rust test, 21 use Rust only as a fixture
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:96 - addon-backed files are not part of the move
> plans/backlog/p-dfcsbdznw5-host-cli-wiring-write-binary-level-rust-tests-for-the-unowned-exit-codes-refusals-and-envelopes-then-retire-about-35-node-files.md:21 - child covering host CLI wiring, parent p-tjt3be7edz
> plans/backlog/p-d7t4mcs37i-fgctl-end-to-end-flows-write-rust-flow-tests-for-init-stage-upgrade-repair-and-uninstall-then-retire-nine-node-files.md:21 - child covering fgctl flows
> plans/backlog/p-nwza2hj7gj-run-supervisor-and-runner-execution-write-rust-tests-for-the-resume-refusals-supersede-paths-and-sigkill-cases-then-retire-nine-node-files.md:21 - child covering run-supervisor and runner
> packages/execution/engine/src/unit_run/start.rs:901 - attempt-still-running; a search of the engine crate's .rs files finds it and resume-in-progress only in this source file
> apps/fgctl/tests/uninstall_surface.rs:4 - a Rust test names a Node test as owner of the real-shim run
> .github/workflows/release-assets-check.yml:106 - CI names Node test files by path (lines 106-109)
> .fgos/config.yaml:471 - release checks run the node and rust suites through 'fgos coding test run'

Source: p-tjt3be7edz

discussion: settled

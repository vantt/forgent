---
id: ds-54gyhhqk3j
title: "Discovery: controller_launch test fails ETXTBSY (Text file busy) under load"
status: settled
source:
  - p-ubm2sm2w6d
created: 2026-12-24
case: wf-run-1798097092950-befef7f3
---

# Discovery: controller_launch test fails ETXTBSY (Text file busy) under load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The failing test now writes its fake systemd-run through the shared install_script door, which has a separate `install` process write the executed file, so a sibling fork cannot hold it open for writing. The change (07266be846, p-egzfva5zkx) is dated six days after the 2026-12-13 report. No code change is expected; a pass in a land gate under load was not checked in this run.

## 4. Quyết định đã chốt

**D1**

> Do not add a retry: fgos_process::test_support reserves retry_on_busy for files the test cannot write itself, and this test writes its own.

**D2**

> Treat the item as already fixed; confirm with the test and a land gate run, then close it through a plan that cites the row.

## Hand-off

**Outcome (the item as written)**

> controller_launch test fails ETXTBSY (Text file busy) under load
> 
> 
> # Why
> 
> Trunk flake reported 2026-12-13 by plan 261213-0816-land-and-run-fail-early-visible: packages/run-supervisor/rust/tests/controller_launch.rs:772 launch_path_builds_scoped_and_plain_commands_and_binding_carries_failure_domain fails ETXTBSY under load; it failed land c-7841-1797168655483 after 55 minutes.
> 
> # Done when
> 
> The test writes and executes its binary so that ETXTBSY cannot occur, reusing the shared retrying runner if one exists, and passes in a land gate under load.
> 
> # Notes
> 
> Related rows on the same failure class: p-5hfbb6fdwk, p-egzfva5zkx, archived p-mepuhdcxuy (copies of an ETXTBSY-retrying runner).

**Verify command**

> cargo test -p fgos-run-supervisor --features supervise --test all controller_launch

**Evidence**

> packages/run-supervisor/rust/tests/controller_launch.rs:782 - the fake systemd-run is written with fgos_process::test_support::install_script
> packages/run-supervisor/rust/tests/controller_launch.rs:684 - the file's other executed script uses the same door
> packages/process/rust/src/test_support.rs:4-8 - install_executable writes the executed copy in its own process, so no retry is needed; retry_on_busy is for production-written files
> commit 07266be846 (2026-12-19) - replaced fs::write plus set_permissions with install_script at both sites; it is an ancestor of HEAD
> plans/261218-1525-land-gate-failure-causes/plan.md:76 - names controller_launch.rs (record #2) among the fixed sites
> packages/run-supervisor/rust/Cargo.toml:63-66 and tests/all.rs:28 - controller_launch is a module of the `all` test target, which requires the supervise feature

Source: p-ubm2sm2w6d

discussion: settled

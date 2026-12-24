---
id: ds-n6t4nh7zle
title: "Discovery: controller_launch test fails ETXTBSY (Text file busy) under load"
status: settled
source:
  - p-ubm2sm2w6d
created: 2026-12-24
case: wf-run-1798096975454-ac96aa1e
---

# Discovery: controller_launch test fails ETXTBSY (Text file busy) under load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The reported test and its sibling in controller_launch.rs now write the scripts they execute through fgos_process::test_support::install_script, which installs the executed copy in a separate process so no forked test thread holds it open. Plan 261218-1525 (phase 2, change 07266be846) made this change for this exact failure (record #2), and its reports show 0 failures of controller_launch in 20 runs under load. No code change is expected; the row only needs confirming and closing.

## 4. Quyết định đã chốt

**D1**

> Use the existing shared door install_script; the retrying runner retry_on_busy is meant for files a test cannot write itself, so it is not needed here.

**D2**

> Change no code for this row. The production writers that keep the ETXTBSY window are already tracked by p-pdzflgdm4e and are outside this item.

**D3**

> The 'passes in a land gate under load' wording is read as passing under load, because the land door has run no gate since 2026-12-16; the plan 261218-1525 stress runs are the evidence.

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

> cargo test -p fgos-run-supervisor --test all controller_launch::

**Evidence**

> packages/run-supervisor/rust/tests/controller_launch.rs:782 - the fake systemd-run of the reported test is written with fgos_process::test_support::install_script
> packages/run-supervisor/rust/tests/controller_launch.rs:684 - the sibling supervisor test writes its host script through the same door
> packages/process/rust/src/test_support.rs:95 - install_script stages the bytes and copies them with the install process, so this process never holds the executed file open for writing
> packages/run-supervisor/rust/Cargo.toml - dev-dependency fgos-process has feature test-support
> plans/261218-1525-land-gate-failure-causes/phase-02-package-executables.md:6 - record #2 is this test at controller_launch.rs:772 failing Text file busy under the land gate
> plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md:68 - controller_launch, 13 tests, 20 runs under combined load, 0 failed
> plans/261218-1525-land-gate-failure-causes/reports/planner-261218-1525-land-gate-failed-causes.md:12 - the land door has run no gate since 2026-12-16

Source: p-ubm2sm2w6d

discussion: settled

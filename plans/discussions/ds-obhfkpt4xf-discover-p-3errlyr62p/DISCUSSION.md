---
id: ds-obhfkpt4xf
title: "Discovery: context_engine test paths_belongs_to_check_only panics on BrokenPipe"
status: settled
source:
  - p-3errlyr62p
created: 2026-12-24
case: wf-run-1798094933449-96ffe482
---

# Discovery: context_engine test paths_belongs_to_check_only panics on BrokenPipe

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The reported race is between a usage refusal exiting early and the test's stdin write. The helper door_with already lets through only BrokenPipe, so the remaining work is to confirm it with repeated runs and close the row. No test was run in this discovery.

## 4. Quyết định đã chốt

**D1**

> Tolerate BrokenPipe in the shared helper door_with (already present); leave the door's refuse-before-read behaviour unchanged.

**D2**

> Add no new test: paths_belongs_to_check_only remains the owning proof.

## Hand-off

**Outcome (the item as written)**

> context_engine test paths_belongs_to_check_only panics on BrokenPipe
> 
> 
> # Why
> 
> Trunk flake reported 2026-12-14 by plan 261213-0816-land-and-run-fail-early-visible: apps/fgos/tests/context_engine.rs paths_belongs_to_check_only panics at line 92 when writeln! to the child's stdin hits BrokenPipe, because the usage-refusing door exits before reading stdin. It failed the p07 land gate after 38 minutes.
> 
> # Done when
> 
> The test tolerates the child exiting before it reads stdin (or does not write stdin to a door that refuses on usage) and passes repeatedly under load.
> 
> # Notes
> 
> Race between child exit and the test's stdin write.

**Verify command**

> for i in 1 2 3 4 5 6 7 8 9 10; do cargo test -p fgos --test context_engine || exit 1; done

**Evidence**

> apps/fgos/tests/context_engine.rs:77-81 - a failed stdin write passes only when the error kind is BrokenPipe
> apps/fgos/tests/context_engine.rs:208-219 - paths_belongs_to_check_only makes three usage-refused calls through door_with
> apps/fgos/src/wiring/context_engine.rs:103-114 - an unknown flag is refused with usage before stdin is read at line 173
> plans/261201-1234-outside-tool-instructions-held-and-selected/reports/phase-07-report.md:39 - this test failed under parallel load and passed when its file ran alone

Source: p-3errlyr62p

discussion: settled

---
id: ds-s4vhdgurc2
title: "Discovery: A land started from a background shell job ignores SIGINT in its gate children, so the host-interrupt bridge test fails the gate"
status: open
source:
  - p-g6izgqgrgf
created: 2026-12-24
case: wf-run-1798071228641-f7516cdd
---

# Discovery: A land started from a background shell job ignores SIGINT in its gate children, so the host-interrupt bridge test fails the gate

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's premise is out of date. The named test is gone and land runs no gate, while the release check step spawn still does not reset SIGINT or SIGQUIT.

**Open: the missing point**

> Whether to close the row as obsolete (recommended), or re-scope it to resetting SIGINT and SIGQUIT for release check steps with a new proof that replaces the removed test.

**Evidence**

> plans/backlog/p-g6izgqgrgf-host-interrupt-bridge-test-fails-the-land-gate-under-load.md:19 - done-when requires proof that a backgrounded land passes this test
> apps/fgos/tests/cli_tests.rs:3811 - this line is now in ExecutionWorld; a search of apps/ and packages/ finds no an_interrupt_of_the_host test
> packages/land/rust/src/land.rs:1886 - land verifies nothing, so no gate run is part of it
> packages/run-supervisor/rust/src/head_request.rs:2801 - the release step pre_exec arms the parent-death signal and dup2 only, with no SIGINT or SIGQUIT reset
> plans/261208-1033-full-gate-green-under-load/reports/phase-03-load-causes.md:53 - the failure came from a launcher that ignored SIGINT

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A land started from a background shell job ignores SIGINT in its gate children, so the host-interrupt bridge test fails the gate
> 
> 
> # Why
> 
> an_interrupt_of_the_host_ends_the_bridge_child_and_everything_it_started (apps/fgos/tests/cli_tests.rs:3811) fails the land gate with 'the host did not end after the interrupt' (30 s). Run alone it passes in 2.4 s, twice. It failed three land gates in a row on 2026-12-09 and looked like a load flake, until it was reproduced with `( cargo test ... & ); wait`. Cause: a land started from a background shell job (`cmd &`) hands its gate children SIGINT set to ignored, because the gate inherits the caller's signal dispositions.
> 
> # Done when
> 
> The land door and the gate runner reset SIGINT and SIGQUIT to default for every gate child (or the test sets its own disposition), and one proof shows that a land started in the background passes this test.
> 
> # Notes
> 
> Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab). Draft items 2 (load flake) and 7 (SIGINT ignored from a background job) of .fgos/runtime/tmp/supervisor-backlog-drafts-261209.md merged into this row on the owner's order (handoff 644c858493f69070): item 7 is the cause of item 2.

**Open point**

> Whether to close the row as obsolete (recommended), or re-scope it to resetting SIGINT and SIGQUIT for release check steps with a new proof that replaces the removed test.

Source: p-g6izgqgrgf

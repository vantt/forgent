---
id: ds-s4vhdgurc2
title: "Discovery: A land started from a background shell job ignores SIGINT in its gate children, so the host-interrupt bridge test fails the gate"
status: paused
source:
  - p-g6izgqgrgf
created: 2026-12-24
case: wf-run-1798071228641-f7516cdd
---

# Discovery: A land started from a background shell job ignores SIGINT in its gate children, so the host-interrupt bridge test fails the gate

discussion: open

## Hand-off

- Exit: pause; nothing goes to a planner. The owner chose to close the row (`q-czwug77br3`, 2026-12-24).
- Outcome: `p-g6izgqgrgf` is set `wontfix`. The reported failure can no longer happen; nothing was delivered.
- Non-goals: no code change, no other row closed.
- Known remainder, accepted by the owner's choice: the release check step spawn does not reset SIGINT or SIGQUIT. Open
  a new row if a test that delivers a real SIGINT from Rust ever fails under a release check started in the background.

## 1. Trạng thái hiện tại

Finished (2026-12-24). The problem the row describes can no longer happen in the form described, and the owner decided
to close the row as `wontfix` (obsolete, not delivered). No open point, no plan needed.

### Discovery's report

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

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| 1 | Is the failing test still there? | Clear: no. Removed on purpose on 2026-12-16 with the behaviour it tested (the Node doctor bridge) | commit `92af376cea`, "SIGINT-interrupt bridge tests ... behaviour removed with the bridge" |
| 2 | Does a land still run gate children? | Clear: no. The land door runs no command | `docs/platform/land/spec.md:140`; `packages/land/rust/src/land.rs:1886` |
| 3 | Can the release check still hand an ignored SIGINT to its steps? | Clear: yes. The step spawn resets neither SIGINT nor SIGQUIT | `packages/run-supervisor/rust/src/head_request.rs`, the `pre_exec` of the gate step |
| 4 | Does that break a test today? | No case found. The tests found that send a real SIGINT are Node tests, and Node resets inherited signals for itself and its children; no Rust test found sends one | `test/run-supervisor/resume-adopts.test.mjs:189`, `test/scripts/run-tests.test.mjs:1721`; probe below |
| 5 | Close the row, or re-scope it to point 3? | Clear: close it | owner answer to `q-czwug77br3` |

Probe for point 4 (2026-12-24, fg-server): started with SIGINT and SIGQUIT ignored, a plain child reads `SigIgn` 0x6
(both ignored); a Node process started the same way reads neither as ignored, and its child reads 0x0.
Not checked: the two Node tests were read, not run from a background job (a shaper runs no tests).

## 4. Quyết định đã chốt

- 2026-12-24, owner (`q-czwug77br3`): close `p-g6izgqgrgf` as `wontfix`; the release check remainder is not fixed now.

## 5. Q&A log

- 2026-12-24, round 1: discovery's evidence rechecked at source and confirmed; points 1 to 4 of section 3 recorded.
- 2026-12-24, round 1: asked `q-czwug77br3`: A close the row (recommended), B re-scope it to point 3. No answer: both stay open.
- 2026-12-24, owner answered `q-czwug77br3`: "Đóng việc" (option A).

## Source item, as discovery received it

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

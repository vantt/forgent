---
id: ds-e772crbn5y
title: "Discovery: head_request and unit_run run_loop tests fail under load on fixed deadlines and event order"
status: settled
source:
  - p-qp6ivithge
created: 2026-12-24
case: wf-run-1798103992815-c7211d1d
---

# Discovery: head_request and unit_run run_loop tests fail under load on fixed deadlines and event order

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> head_request fails on fixed 15 s reply-read and 20 s ticket-settle deadlines. run_loop's a_batch_throws test orders two failures by 10 ms and 400 ms sleeps, which load can invert. Both are fixable in the tests, with no product change.

## 4. Quyết định đã chốt

**D1**

> head_request: block on the event itself (the REPLY frame, the ticket leaving 'running') and keep only a long hang guard, not a tight wall deadline. Check the served verb_timeout (often 5 s) and wait_for_log (5 s) for the same weakness.

**D2**

> run_loop: keep the 'first in time, not first in order' assertion and force the finish order with an event (the late seat waits for the early seat's signal), so the result does not depend on scheduling. Dropping the assertion would weaken a proof of behaviour that still exists.

**D3**

> supervision_verbs deadline tests stay on p-jsmjpfypeq.

## Hand-off

**Outcome (the item as written)**

> head_request and unit_run run_loop tests fail under load on fixed deadlines and event order
> 
> 
> # Why
> 
> Plan 261218-1525 phase 4 stress (load 6-23): run-supervisor head_request failed 6 times on its fixed 15 s reply / 20 s settle deadlines, and execution unit_run run_loop::a_batch_throws... failed twice with two failures arriving out of time order. All pass alone; they redden gates on a busy machine.
> 
> # Done when
> 
> head_request waits on the event it needs rather than a fixed wall deadline, run_loop asserts order-independent facts, and both pass 20 of 20 under the phase 4 stress protocol.
> 
> # Notes
> 
> From plan:261218-1525-land-gate-failure-causes phase 4 closing report. supervision_verbs full-tick deadline stays on p-jsmjpfypeq.

**Verify command**

> cargo test -p fgos-run-supervisor --features supervise --test all head_request:: && cargo test -p fgos-execution-engine --test unit_run run_loop::

**Evidence**

> packages/run-supervisor/rust/tests/head_request.rs:471 - client read timeout is a fixed 15 s (also :583, :620)
> packages/run-supervisor/rust/tests/head_request.rs:973 - settled_ticket panics 'the release run did not settle' after 20 s
> packages/execution/engine/tests/unit_run.rs:2907 - the test makes one failure late (400 ms) and one early (10 ms) by sleeps
> packages/execution/engine/tests/unit_run.rs:1890 - the scripted sleep starts only when a seat reaches dispatch
> packages/execution/engine/src/unit_run/run.rs:2943 - the batch throws the failure whose job finished first
> plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md - 6 head_request failures and 2 of 20 run_loop inversions at load 6-23; all passed alone

Source: p-qp6ivithge

discussion: settled

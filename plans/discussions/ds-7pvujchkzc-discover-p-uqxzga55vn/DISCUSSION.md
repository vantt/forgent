---
id: ds-7pvujchkzc
title: "Discovery: Head forwarder read_answer ignores data.refusals[].code, so a relay refusal loses its code"
status: settled
source:
  - p-uqxzga55vn
created: 2026-12-24
case: wf-run-1798146136245-2e87106f
---

# Discovery: Head forwarder read_answer ignores data.refusals[].code, so a relay refusal loses its code

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already delivered by the p-a3pwwllx27 work: read_answer takes the code from the first data.refusals[] entry, one forwarder test proves it, and the relay passes that code to the caller. The related row had the same cause. Do not implement it again; what is left is closing the row.

## 4. Quyết định đã chốt

**D1**

> No change to forwarder.rs or its test: the existing test a_failure_document_listing_refusals_answers_with_the_first_code_and_every_entry already owns this behaviour (one proof per behaviour).

**D2**

> Same cause as p-a3pwwllx27 (its cause 1). The pre-fix reproduction through the relay is recorded in that row's lead report of 2026-12-19 03:07.

**D3**

> The row can close done only through a plan that cites it under source, so closing it takes a thin plan with no code change.

**D4**

> The later host-output-unreadable recurrence in the 2026-12-20 coach report concerns the reply size of workflow propose and is outside this row.

## Hand-off

**Outcome (the item as written)**

> Head forwarder read_answer ignores data.refusals[].code, so a relay refusal loses its code
> 
> 
> # Why
> 
> The head relay's read_answer in forwarder.rs does not read data.refusals[].code from the host answer. A refusal that carries its reason only in that array reaches the lead without its code, so the lead cannot tell refusals apart. Found while a confined lead was stuck on workflow refusals; not yet reproduced through the relay.
> 
> # Done when
> 
> A refusal whose code sits only in data.refusals[].code reaches the caller with that code, proven by one test at the forwarder; first reproduce it through the relay and record the result.
> 
> # Notes
> 
> Related: p-a3pwwllx27 (propose refusal cut off). Check whether that row's cause is the same before treating them as one.

**Verify command**

> cargo test -p fgos-session-host --test forwarder a_failure_document_listing_refusals_answers_with_the_first_code_and_every_entry

**Evidence**

> packages/session-host/rust/src/forwarder.rs:592 - refusals[] is read from data or the document; the first entry's code becomes the code and all entries become the message
> packages/session-host/rust/tests/forwarder.rs:689 - forwarder test for a failure document whose codes sit only in data.refusals[]
> packages/run-supervisor/rust/src/head_request.rs:2349 - the relay calls read_answer and returns its code in Outcome::RouteRefused
> apps/fgos/src/wiring/workflow.rs:783 - a refused proposal exits 1 with the proposal as data, so refusals[] is where read_answer looks
> CHANGELOG.md:180 - the relay now reports a propose refusal list as its first code and joined message (under v0.2.0-rc.46, 2026-12-19)
> plans/261219-0304-fast-p-a3pwwllx27/reports/lead-261219-0307-propose-refusal-root-cause.md:10 - pre-fix cause and reproduction through the relay (host-output-unreadable)

Source: p-uqxzga55vn

discussion: settled
